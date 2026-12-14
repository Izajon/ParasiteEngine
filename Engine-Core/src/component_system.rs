use std::{any::{Any, TypeId}, collections::HashMap, sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize}};

use crate::sparse_set::SparseSet;

pub struct Factory(Box<dyn Fn(&mut dyn ComponentBlock, &Entity)>);

pub struct Entity{
	pub id: usize,
	pub is_active: bool, 
}
pub struct World{
	comp_map: HashMap<TypeId, Box<dyn ComponentBlock>>,
	Requireds: HashMap<TypeId, Factory>,
	highest_entity: usize,
	free_entities: Vec<usize>,
}
impl World{
	pub fn init() -> Self{
		Self { 
			comp_map: HashMap::new(), 
			Requireds: HashMap::new(), 
			highest_entity: 0, 
			free_entities: Vec::new(),
		}
	}
	pub fn add_component_block(&mut self, typeid: TypeId, cb: Box<dyn ComponentBlock>){
		self.comp_map.insert(typeid, cb);
	}

	pub fn register_entity(&mut self) -> Entity {
	    let entity_id = match self.free_entities.pop() {
       		Some(id) => id,
	        None => {
       		    let id = self.highest_entity;
       			self.highest_entity += 1;
           		id
       		}
	    };

   		let e = Entity {
        	id: entity_id,
    	    is_active: true,
	    };

		for i in self.Requireds.iter(){
			let BlockRef = match self.comp_map.get_mut(i.0){
				None => {panic!("Tring to make unregisterd component!");}
				Some(v) => v
			};

			let r = &mut(**BlockRef);

			i.1.0(r, &e);
		}

		e
	}

	pub fn register_required_component<T: Required + 'static>(&mut self, func: Factory){
		self.Requireds.insert(TypeId::of::<T>(), func);
	}

	pub fn get_comp_index(&self, typeid: &TypeId, e: &Entity) -> Option<usize>{
		self.comp_map[typeid].get_comp_index(e)
	}
	pub fn delete_comp(&mut self, typeid: &TypeId, e: &Entity){
		self.comp_map.get_mut(typeid).unwrap().delete_comp(e);
	}
	pub fn active_comp(&mut self, typeid: &TypeId, e: &Entity){
		self.comp_map.get_mut(typeid).unwrap().active_comp(e);
	}
	pub fn inactive_comp(&mut self, typeid: &TypeId, e: &Entity){
		self.comp_map.get_mut(typeid).unwrap().inactive_comp(e);
	}
	pub fn add_comp<T: Component + 'static>(&mut self, comp: T, e: &Entity){
		(*self.comp_map.get_mut(&TypeId::of::<T>()).unwrap().as_any_mut().downcast_mut::<SparseSet<T>>().unwrap()).add_object(comp, e);
	}
	pub fn get_comp_ref<T: Component + 'static>(&mut self, id: usize){
		(*self.comp_map.get_mut(&TypeId::of::<T>()).unwrap().as_any_mut().downcast_mut::<SparseSet<T>>().unwrap()).get_object_ref(id);
	}
		pub fn get_comp_mut<T: Component + 'static>(&mut self, id: usize){
		(*self.comp_map.get_mut(&TypeId::of::<T>()).unwrap().as_any_mut().downcast_mut::<SparseSet<T>>().unwrap()).get_object_mut(id);
	}

	pub fn delete_entity(&mut self, e: Entity){ //I used Entity instead of &Entity becouse when deleting the Entity it would consume it
		for i in self.comp_map.iter_mut(){
			(*i.1).as_mut().delete_comp(&e); 
		}

		if e.id == self.highest_entity{return;}
		self.free_entities.push(e.id);
	}
}
pub trait Component: Any{
	fn set_activation(&mut self, activate: bool);

	fn is_active(&self) -> bool;

	//optonal function that is called only once: at moment of adding component to Entity
	//it's still called, even if entity isn't active 
	fn on_awake(&self, entity: &Entity, world: &World){}
	
	//This is called once: after on_awake
	fn on_start(&self, entity: &Entity, world: &World);

	//It's called every frame
	fn on_update(&self, entity: &Entity, world: &World);

	//optional function called every frame, but after on_update 
	fn on_late_update(&self, entity: &Entity, world: &World){}

	//optional function called fixed amount of times every second
	//it will be determined by fixed_calls field in World(50 by default)
	fn on_fixed_update(&self, entity: &Entity, world: &World){}
}

pub fn downcast_component<T: Component>(component: &dyn Component) -> Option<&T> {
    let any: &dyn Any = component;
    any.downcast_ref::<T>()
}

pub trait ComponentBlock{
	fn as_any(&self) -> &dyn Any;
	fn as_any_mut(&mut self) -> &mut dyn Any;
	fn get_comp_index(&self, e: &Entity) -> Option<usize>;
	fn delete_comp(&mut self, e: &Entity);
	fn active_comp(&mut self, e: &Entity);
	fn inactive_comp(&mut self, e: &Entity);
	fn init() -> Self where Self: Sized;
}

//This is a marker trait. Every component that's Required needs to implement this. 
//It blocks the situation, where someone makes some non-requierd core component(like SpriteRenderer) an Required component 
pub trait Required{}
