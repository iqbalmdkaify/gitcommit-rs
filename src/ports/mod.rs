pub mod config_source;
pub mod diff_budget;
pub mod git;

/** Identifies which port an adapter fills, so AppCtx can tell adapters
apart after they are type-erased into `Box<dyn SuperPort>`.
`non_exhaustive` so new ports can be added without breaking matches in
the binary crate (main.rs must keep a `_` arm). */
#[non_exhaustive]
pub enum WhichAdapter {
    /** Git repository access, see `ports::git::Git` */
    Git,
    /** Config loading, see `ports::config_source::CfgSource` */
    ConfigLoader,
}

pub trait SuperPort {
    fn which_port(&self) -> WhichAdapter;
}
