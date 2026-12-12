use color_print::cprintln;
use htc::regions::CrousRegion;

use crate::actions::{Executable, ExecutionResult};

pub struct HelpAction {
}

impl HelpAction {
    pub fn new() -> Self {
        Self{}
    }

    pub fn execute_inner(&self) -> Result<(), ExecutionResult> {
        cprintln!("<bold>Regions you can scrape:</bold>");
        for region in CrousRegion::iter() {
            println!(" - {}",region);
        }

        Ok(())
    }
}

impl Executable for HelpAction {
    fn execute(&self) -> std::pin::Pin<Box<dyn Future<Output = Result<(), ExecutionResult>> + Send + '_>> {
        Box::pin(async move{
            self.execute_inner()
        })
    }
}


