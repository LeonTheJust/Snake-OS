use alloc::string::String;
use spin::Mutex;
use crate::directory::Directory;
use crate::file::File;
use crate::serial::emergency_message;

pub struct FileSystem{
    files : [Option<File>; 16],
    file_count : usize,
    file_directories : [Option<usize>; 16],
    directories : [Option<Directory>; 16],
    current_directory : Option<usize>,
}

impl FileSystem{
    pub const fn new() -> FileSystem{
        let files = [const { None }; 16];
        let file_count = 0;
        let file_directories = [None; 16];
        let directories = [const { None }; 16];
        let current_directory = None;
        FileSystem{files, file_count, file_directories, directories, current_directory}
    }

    pub fn create(&mut self, name: String) -> bool {
        for i in 0..16 {
            if self.files[i].is_none() {
                self.files[i] = Some(File::new(name));
                self.file_directories[i] = self.current_directory;
                self.file_count += 1;
                return true;
            }
        }
        false
    }

    pub fn find(&self, name : String) -> Option<usize>{
        for i in 0..16{
            if self.file_directories[i] != self.current_directory{
                continue;
            }
            let Some(file) = &self.files[i] else { continue; };
            let temp = core::str::from_utf8(&file.name[..file.name_len]).unwrap();
            if(temp == name){
                return Some(i);
            }
        }
        return None;
    }

    fn find_directory(&self, name : &str, parent : Option<usize>) -> Option<usize>{
        for i in 0..16{
            let Some(directory) = &self.directories[i] else { continue; };
            if directory.parent == parent && directory.name() == name{
                return Some(i);
            }
        }
        return None;
    }

    pub fn create_directory(&mut self, name : &str) -> Result<(), &'static str>{
        if name.is_empty() || name.len() > 16 || name.contains('/') || name == "." || name == ".."{
            return Err("Invalid directory name.");
        }
        if self.find_directory(name, self.current_directory).is_some(){
            return Err("Directory already exists.");
        }
        for i in 0..16{
            if self.directories[i].is_none(){
                self.directories[i] = Some(Directory::new(name, self.current_directory));
                return Ok(());
            }
        }
        Err("Directory table full.")
    }

    pub fn change_directory(&mut self, path : &str) -> bool{
        let mut directory = self.current_directory;
        if path.starts_with('/'){
            directory = None;
        }
        for name in path.split('/'){
            match name{
                "" | "." => {}
                ".." =>{
                    if let Some(index) = directory{
                        directory = self.directories[index].as_ref().unwrap().parent;
                    }
                }
                _ =>{
                    let Some(index) = self.find_directory(name, directory) else { return false; };
                    directory = Some(index);
                }
            }
        }
        self.current_directory = directory;
        true
    }

    pub fn delete(&mut self, name : String){
        let index = self.find(name.clone()).unwrap();
        self.files[index] = None;
        self.file_count-=1;
    }

    pub fn read(&mut self, name : String) -> Option<String>{
        let index_temp = self.find(name.clone());
        if(index_temp != None){
            let index = index_temp.unwrap();
            let file = self.files[index].as_mut().unwrap();
            let contents = core::str::from_utf8(&file.contents[0..file.content_len]).unwrap();
            return Some(contents.parse().unwrap());
        }
        emergency_message("not found");
        return None;
    }

    pub fn list(&mut self) -> String{
        let mut list: String = String::new();
        for i in 0..16{
            if self.file_directories[i] != self.current_directory{
                continue;
            }
            match &self.files[i] {
                Some(file) =>{
                let file_name = core::str::from_utf8(&file.name[..file.name_len]).unwrap();
                list.push_str(file_name);
                list.push_str(" ");}
                None =>{}
            }
        }
        for directory in self.directories.iter().flatten(){
            if directory.parent == self.current_directory{
                list.push_str(directory.name());
                list.push_str("/ ");
            }
        }
        return list;
    }

    pub fn write(&mut self, name : String, contents : String){
        let index_temp = self.find(name.clone());
        if index_temp != None{
            let index = index_temp.unwrap();
            let file = self.files[index].as_mut().unwrap();
            let bytes = contents.as_bytes();
            let mut content : [u8;256] = [0;256];
            content[..bytes.len()].copy_from_slice(bytes);
            file.contents = content;
            file.write(contents);
        }
        else{
            emergency_message("No file found to write: ");
            emergency_message(name.as_str());
            emergency_message("yeah");
        }
    }
}

pub static FILESYSTEM : Mutex<FileSystem> = Mutex::new(FileSystem::new());
