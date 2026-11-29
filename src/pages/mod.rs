//! The pages of the application. Each page module has
//! `handle(&mut Ctx)`, which applies the edits and the button of the
//! submitted form, and `render(&mut Ctx) -> String`, which returns the body
//! of the page.

use crate::ctx::{Ctx, Tab};

pub mod analysis;
pub mod design;
pub mod evaluate;
pub mod nextrun;
pub mod import;
pub mod optimize;
pub mod runs;
pub mod sheet;
pub mod setup;

pub fn handle(tab: Tab, ctx: &mut Ctx) {
    match tab {
        Tab::Setup => setup::handle(ctx),
        Tab::Design => design::handle(ctx),
        Tab::Runs => runs::handle(ctx),
        Tab::Analysis => analysis::handle(ctx),
        Tab::Optimize => optimize::handle(ctx),
        Tab::Evaluate => evaluate::handle(ctx),
    }
}

pub fn render(tab: Tab, ctx: &mut Ctx) -> String {
    match tab {
        Tab::Setup => setup::render(ctx),
        Tab::Design => design::render(ctx),
        Tab::Runs => runs::render(ctx),
        Tab::Analysis => analysis::render(ctx),
        Tab::Optimize => optimize::render(ctx),
        Tab::Evaluate => evaluate::render(ctx),
    }
}
