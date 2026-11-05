// Parses command-line arguments, constructs every adapter
// exactly once, packs them into an AppContext, and starts the chosen frontend.

use clap::Parser;
use gitcommit_rs::app::controller::{AppCtx, Controller};
use gitcommit_rs::domain::args::Args;
use gitcommit_rs::infra::git_cli::{GitRepo, InitMode};
use gitcommit_rs::infra::toml_config::CfgLoader;

fn main() {
    let args = Args::parse();
    dbg!(&args);

    let mut ctx: AppCtx = AppCtx::init();

    // NOTE: Create the contexts

    // Config Adapter
    AppCtx::add_adapter(&mut ctx, Box::new(CfgLoader {}));

    // Git Adapter
    AppCtx::add_adapter(&mut ctx, Box::new(GitRepo::<InitMode>::init()));

    // Declare and load the controller with context and args
    let controller: Controller = Controller::init(ctx, args);

    controller.run();
}
