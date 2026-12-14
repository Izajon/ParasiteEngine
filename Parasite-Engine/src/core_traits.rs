//this file doesn't contain Component trait becouse it' in Engine-Core/src/component_system.rs
//rule number 1: don't ask why Component trait isn't here

use engine_core::component_system::{Entity, World};

pub trait TriggerHandler{
	fn init(&mut self, trigger_parent: &Entity, world: &World);
	fn on_enter(&mut self, entering_entity: &Entity, trigger_parent: &Entity, world: &mut World){}
	fn on_exit(&mut self, exiting_entity: &Entity, trigger_parent: &Entity, world: &mut World){}
}