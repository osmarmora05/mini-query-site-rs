pub mod cli;
pub mod search_engine;
pub mod utils;

use cli::run;
use inquire::error::InquireResult;

fn main() -> InquireResult<()> {
    if let Err(err) = run() {
        eprintln!("{}", err);
    }

    Ok(())
}
