//! SDK client camera and fog events.
use mod_api::{ClientHost, FogType, FovPlayer};
use crate::forge::BusEvent;

pub struct FovArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub player: &'a FovPlayer,
    pub base: f32,
    pub modifier: &'a mut f32,
}
pub struct ComputeFovModifierEvent;
impl BusEvent for ComputeFovModifierEvent { type Args<'a> = FovArgs<'a>; }

pub struct FogColorArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub partial: f32,
    pub camera: [f64; 3],
    pub fog_type: FogType,
    pub rgb: &'a mut [f32; 3],
}
pub struct ComputeFogColor;
impl BusEvent for ComputeFogColor { type Args<'a> = FogColorArgs<'a>; }

pub struct CameraPoseArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub partial: f32,
    pub position: &'a mut [f64; 3],
    pub yaw: &'a mut f32,
    pub pitch: &'a mut f32,
}
pub struct CameraPose;
impl BusEvent for CameraPose { type Args<'a> = CameraPoseArgs<'a>; }

pub struct CameraRollArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub partial: f32,
    pub roll: &'a mut f32,
}
pub struct CameraRoll;
impl BusEvent for CameraRoll { type Args<'a> = CameraRollArgs<'a>; }

#[allow(non_snake_case)]
pub mod ViewportEvent {
    pub use super::{CameraPose, CameraRoll, ComputeFogColor};
}
