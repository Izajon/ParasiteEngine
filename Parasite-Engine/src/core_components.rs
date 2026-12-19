use engine_core::component_system::{Component, Entity, World};
use engine_macros::register_component;
use glam::Vec2;
use std::{cmp::Ordering, sync::atomic};

use crate::core_traits::TriggerHandler;

#[register_component(no_active)]
pub struct HierarchyManager{
	pub parent: Option<usize>, //this is Option becouse not every entity has parent. It's id of parent.
	pub childs: Vec<usize>, //list of id's of childs of this entity 
}
impl Component for HierarchyManager{
	fn set_activation(&mut self, activate: bool) {
		panic!("trying to change activation state of no_active component");
	}
	fn is_active(&self) -> bool {
		true
	}
	fn on_start(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
	fn on_update(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
}


//Every entity needs to have that. I will block attempts of deleting it in World structure code
#[register_component(no_active)]
pub struct Transform2D{
	pub position: Vec2,
	pub rotation: f32,
	pub scale: Vec2, 
}
impl Component for Transform2D{
	fn set_activation(&mut self, activate: bool) {
		panic!("trying to change activation state of no_active component");
	}
	fn is_active(&self) -> bool {
		true
	}
	fn on_start(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
	fn on_update(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
}

#[register_component]
pub struct SpriteRenderer{
	pub image_path: String,
	texture_id: usize,
}
impl Component for SpriteRenderer {
	fn set_activation(&mut self, activate: bool) {
		self.active.store(activate, atomic::Ordering::Relaxed);
	}

	fn is_active(&self) -> bool {
		self.active.load(atomic::Ordering::Relaxed)
	}
	//there will be collision checking, but I'm too lazy to write it now
	//TODO: write collision chceking
	fn on_start(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
	fn on_update(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
}

#[register_component]
pub struct RectCollider{
	pub size: Vec2, //this is size of the collider
	pub trigger_handler: Option<Box<dyn TriggerHandler>> //if this is None, than Collider isn't a Trigger
}
impl Component for RectCollider {
	fn set_activation(&mut self, activate: bool) {
		self.active.store(activate, atomic::Ordering::Relaxed);
	}

	fn is_active(&self) -> bool {
		self.active.load(atomic::Ordering::Relaxed)
	}
	//there will be collision checking, but I'm too lazy to write it now
	//TODO: write collision chceking
	fn on_start(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
	fn on_update(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
}


//Every entity needs to have that. I will block attempts of deleting it in World structure code
#[register_component(no_active)]
pub struct Tag(&'static str);
impl Component for Tag {
	fn set_activation(&mut self, activate: bool) {
		panic!("trying to change activation state of no_active component");
	}
	fn is_active(&self) -> bool {
		true
	}
	fn on_start(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
	fn on_update(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
}

#[register_component]
pub struct LifeTimer{
	time: atomic::AtomicU32, //those are milisecons
	event: Box<dyn FnOnce(&Entity) + Send + Sync>, //this is pointer to a function that is called when timer ends counting down, for example delete() or something
}
impl Component for LifeTimer {
	fn set_activation(&mut self, activate: bool) {
		self.active.store(activate, atomic::Ordering::Relaxed);
	}

	fn is_active(&self) -> bool {
		self.active.load(atomic::Ordering::Relaxed)
	}
	fn on_start(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
	//TODO: write countdown logic
	fn on_update(&self, entity: &engine_core::component_system::Entity, world: &engine_core::component_system::World) {}
}

fn initialize_core_components(wrld: &mut World){
	
}
