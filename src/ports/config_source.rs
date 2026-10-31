use crate::domain::{
    config::{Cfg, CfgChoice},
    error::AppError,
};

pub trait CfgSource {
    // the adapter - CfgLoader will implement the actual body of this method
    // since the logic changes based on which type of config file is accepted
    fn load(&self, choice: CfgChoice) -> Result<Cfg, AppError>;
}
