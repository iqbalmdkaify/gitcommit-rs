// Gets the context(bundle of responsible adapters) from main.rs,
// talks to the presentation layer
// (controller -> presentation layer: View States(verbs), presentation -> controller: Intents)

use crate::{
    domain::args::Args,
    ports::SuperPort,
    ui::{cli::CLI, tui::app::TUI},
};

pub struct AppCtx {
    adapters: Vec<Box<dyn SuperPort>>,
}

impl AppCtx {
    pub fn init() -> Self {
        Self {
            adapters: Vec::new(),
        }
    }

    pub fn add_adapter(&mut self, for_adapater: Box<dyn SuperPort>) {
        self.adapters.push(for_adapater);
    }
}

pub struct Controller {
    ctx: AppCtx,
    args: Args,
}

impl Controller {
    pub fn init(ctx: AppCtx, args: Args) -> Self {
        Self { ctx, args }
    }

    pub fn context(&self) -> &AppCtx {
        &self.ctx
    }

    pub fn args(&self) -> &Args {
        &self.args
    }

    pub fn run(&self) {
        // a. decide which presentation layer and initialize it
        match self.args.tui {
            true => TUI::init(),
            false => CLI::init(),
        };

        unimplemented!()
    }
}
