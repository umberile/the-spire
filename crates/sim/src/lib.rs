//! The Spire's simulation. No graphics, no sound, no clock: give it input one
//! tick at a time and it always does the same thing.

pub mod body;
pub mod bot;
pub mod bvh;
pub mod dials;
pub mod geo;
pub mod harbour;
pub mod level;
pub mod places;
pub mod plainer;
pub mod player;
pub mod rng;
pub mod sdf;
pub mod sim;
pub mod watch;
pub mod words;
pub mod works;
pub mod world;

pub use glam;
