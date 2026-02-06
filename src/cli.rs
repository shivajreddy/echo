
#[derive(Debug)]
pub enum Commands {
    ListVoices,

    FromFile {
    }
}


pub struct Cli {
    pub command::Option<Commands>
}

pub fn init_cli() {}
