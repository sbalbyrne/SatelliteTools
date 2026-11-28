use std::env;

pub fn current_dir() -> String {
    return env::current_dir().unwrap().to_str().unwrap().replace("\\","/");
}