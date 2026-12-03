//! The `dbconfig:*` console commands.

mod create;
mod purge;
mod set;
mod show;
mod sync;

use laravel::container::Registrar;

pub use create::ConfigCreate;
pub use purge::ConfigPurge;
pub use set::ConfigSet;
pub use show::ConfigShow;
pub use sync::ConfigSync;

pub(crate) fn register(app: &mut Registrar) {
    let commands = app.commands();

    commands.add::<ConfigCreate>();
    commands.add::<ConfigPurge>();
    commands.add::<ConfigSet>();
    commands.add::<ConfigShow>();
    commands.add::<ConfigSync>();
}
