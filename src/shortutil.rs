//! To be perfectly honest. This could probably be removed.
//! 
//! Or more could be moved in. Oh, the joys of coding...
use std::env;

/// Gets the current directory, replaces backslashes with slashes.
/// 
/// Why you may ask? I don't know? I prefer slashes I suppose. *kicks a can*
pub fn current_dir() -> String {
    return env::current_dir().unwrap().to_str().unwrap().replace("\\","/");
}