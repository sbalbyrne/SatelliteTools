use std::env;

pub fn currentDir() -> String {
    return env::current_dir().unwrap().to_str().unwrap().replace("\\","/");
}