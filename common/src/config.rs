use std::io;
use windows::Win32::Foundation::*;
use std::hashmap::HashMap
use std::path::PathBuf;

enum AccessEnum {
    rw,
    r,
    n,
}


pub struct Config {
    initialized: Bool,
    accessType: AccessEnum,
    loaded: HashMap<HashMap>
    staged: HashMap<HashMap>
    configPath: PathBuf
}

impl Config {
    pub fn init(accessType: AccessEnum) {
        let accessType = accessType;
        let configPath = PathBuf::from("./config/mainConf.json")

    }
}