use alloc::string::ToString;
use bootloader_api::info::FrameBuffer;

use crate::file_system::FILESYSTEM;
use crate::serial::emergency_message;
use crate::text_render::{CELL_SIZE, delete_character, draw_character};

const MARGIN: usize = 8;
const LINE_HEIGHT: usize = CELL_SIZE + 4;
const PROMPT: &str = "> ";

struct CommandBuffer {
    command: [u8; 128],
    len: usize,
}

impl CommandBuffer {
    fn new() -> Self {
        Self {
            command: [0; 128],
            len: 0,
        }
    }

    fn push(&mut self, character: char) -> bool {
        if self.len == self.command.len() {
            return false;
        }
        // The keyboard decoder supplies ASCII characters.
        self.command[self.len] = character as u8;
        self.len += 1;
        true
    }

    fn delete(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        self.len -= 1;
        true
    }

    fn current_command(&self) -> &str {
        core::str::from_utf8(&self.command[..self.len]).unwrap()
    }

    fn flush(&mut self) {
        self.len = 0;
    }
}

pub struct CommandParser {
    command_buffer: CommandBuffer,
}

impl CommandParser {
    pub fn new() -> Self {
        Self {
            command_buffer: CommandBuffer::new(),
        }
    }

    pub fn handle_key(&mut self, scancode: u8, character: char, terminal: &mut Terminal<'_>) {
        if scancode == 0x1c {
            terminal.newline();
            self.lex(terminal);
            self.command_buffer.flush();
            terminal.print(PROMPT);
        } else if scancode == 0x0e {
            if self.command_buffer.delete() {
                terminal.backspace();
            }
        } else if character.is_ascii_graphic() || character == ' ' {
            if self.command_buffer.push(character) {
                terminal.put_char(character);
            }
        }
    }

    fn lex(&self, terminal: &mut Terminal<'_>) {
        let line = self.command_buffer.current_command().trim_start();
        if line.is_empty() {
            return;
        }

        let (command, arguments) = match line.split_once(' ') {
            Some(parts) => parts,
            None => (line, ""),
        };
        let arguments = arguments.trim_start();
        let filename = arguments.trim_end();

        if command == "help" {
            terminal.help();
        } else if command == "say" {
            if arguments.is_empty() {
                terminal.print_line("Usage: say <message>");
            } else {
                terminal.say(arguments);
            }
        } else if command == "hello" {
            terminal.print_line("Hello <3");
        } else if command == "ls" {
            terminal.list();
        } else if command == "createdir" || command == "cd" {
            if filename.is_empty() {
                terminal.print("Usage: ");
                terminal.print(command);
                terminal.print_line(" <directory>");
            } else if command == "createdir" {
                terminal.create_directory(filename);
            } else {
                terminal.change_directory(filename);
            }
        } else if command == "write" {
            if let Some((filename, contents)) = arguments.split_once(' ') {
                terminal.write(filename, contents);
            } else {
                terminal.print_line("Usage: write <file> <text>");
            }
        } else if command == "create" || command == "read" || command == "delete" {
            if filename.is_empty() {
                terminal.print("Usage: ");
                terminal.print(command);
                terminal.print_line(" <file>");
            } else if command == "create" {
                terminal.create(filename);
            } else if command == "read" {
                terminal.read(filename);
            } else {
                terminal.delete(filename);
            }
        } else {
            terminal.wrong_command(command);
        }
    }
}

pub struct Terminal<'a> {
    framebuffer: &'a mut FrameBuffer,
    x: usize,
    y: usize,
}

impl<'a> Terminal<'a> {
    pub fn new(framebuffer: &'a mut FrameBuffer) -> Self {
        let mut terminal = Self {
            framebuffer,
            x: MARGIN,
            y: MARGIN,
        };
        terminal.print("SnakeOS\nType help for commands.\n\n");
        terminal.print(PROMPT);
        terminal
    }

    fn backspace(&mut self) {
        if self.x == MARGIN {
            self.y = self.y.saturating_sub(LINE_HEIGHT).max(MARGIN);
            self.x = MARGIN + self.columns() * CELL_SIZE;
        }
        self.x -= CELL_SIZE;
        delete_character(self.framebuffer, self.y, self.x);
    }

    fn columns(&self) -> usize {
        (self.framebuffer.info().width.saturating_sub(2 * MARGIN) / CELL_SIZE).max(1)
    }

    fn newline(&mut self) {
        self.x = MARGIN;
        self.y += LINE_HEIGHT;
        let info = self.framebuffer.info();
        if self.y + CELL_SIZE + MARGIN > info.height {
            let row_bytes = info.stride * info.bytes_per_pixel;
            let scroll_bytes = LINE_HEIGHT * row_bytes;
            let screen = &mut self.framebuffer.buffer_mut()[..info.height * row_bytes];
            let start = (MARGIN * row_bytes).min(screen.len());
            if screen.len() - start >= scroll_bytes {
                screen.copy_within(start + scroll_bytes.., start);
                let end = screen.len() - scroll_bytes;
                screen[end..].fill(0);
            }
            self.y -= LINE_HEIGHT;
        }
    }

    fn put_char(&mut self, character: char) {
        if character == '\n' {
            self.newline();
            return;
        }
        if self.x >= MARGIN + self.columns() * CELL_SIZE {
            self.newline();
        }
        draw_character(self.framebuffer, self.y, self.x, character);
        self.x += CELL_SIZE;
    }

    fn print(&mut self, text: &str) {
        for character in text.chars() {
            self.put_char(character);
        }
    }

    fn print_line(&mut self, text: &str) {
        self.print(text);
        self.newline();
    }

    fn help(&mut self) {
        self.print(
            "Commands\n\
                 help                Show this list\n\
                 hello               Print a greeting\n\
                 ls                  List files and directories\n\
                 createdir <name>    Create a directory\n\
                 cd <directory>      Change directory\n\
                 say <message>       Print a message\n\
                 create <file>       Create a file\n\
                 read <file>         Show file contents\n\
                 write <file> <text> Write to a file\n\
                 delete <file>       Delete a file\n",
        );
    }

    fn say(&mut self, message: &str) {
        emergency_message(message);
        emergency_message("\n");
        self.print_line(message);
    }

    fn wrong_command(&mut self, command: &str) {
        self.print("Unknown command: ");
        self.print_line(command);
    }

    fn create(&mut self, filename: &str) {
        if FILESYSTEM.lock().create(filename.to_string()) {
            self.print_line("File created.");
        } else {
            self.print_line("Filesystem full.");
        }
    }

    fn list(&mut self) {
        let files = FILESYSTEM.lock().list();
        if files.is_empty() {
            self.print_line("No files.");
        } else {
            self.print_line(files.trim_end());
        }
    }

    fn create_directory(&mut self, name: &str) {
        let result = FILESYSTEM.lock().create_directory(name);
        match result {
            Ok(()) => self.print_line("Directory created."),
            Err(message) => self.print_line(message),
        }
    }

    fn change_directory(&mut self, path: &str) {
        if !FILESYSTEM.lock().change_directory(path) {
            self.print_line("No such directory.");
        }
    }

    fn read(&mut self, filename: &str) {
        let contents = FILESYSTEM.lock().read(filename.to_string());
        if let Some(contents) = contents {
            emergency_message(&contents);
            self.print_line(&contents);
        } else {
            self.print_line("No such file.");
        }
    }

    fn write(&mut self, filename: &str, contents: &str) {
        let mut filesystem = FILESYSTEM.lock();
        if filesystem.find(filename.to_string()).is_some() {
            filesystem.write(filename.to_string(), contents.to_string());
            self.print_line("File written.");
        } else {
            self.print_line("No such file.");
        }
    }

    fn delete(&mut self, filename: &str) {
        let mut filesystem = FILESYSTEM.lock();
        if filesystem.find(filename.to_string()).is_some() {
            filesystem.delete(filename.to_string());
            self.print_line("File deleted.");
        } else {
            self.print_line("No such file.");
        }
    }
}
