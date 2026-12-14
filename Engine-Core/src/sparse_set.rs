use std::any::Any;

use crate::component_system::{Component, ComponentBlock, Entity, downcast_component};

pub struct SparseSet<T> {
	sparse: Vec<Option<usize>>,
	dense: Vec<T>,
	dense_entities: Vec<usize>
}

impl<T> SparseSet<T> {
	pub fn new() -> Self{
		Self { sparse: Vec::new(), dense: Vec::new(), dense_entities: Vec::new() }
	}
	pub fn get_index(&self, e: &Entity) -> Option<usize> {
		let idx = e.id;

		if idx >= self.sparse.len() {
			return None;
		}

		self.sparse[idx]
	}

	pub fn get_object_ref(&self, i: usize) -> Option<&T> {
		self.dense.get(i)
	}

	pub fn get_object_mut(&mut self, i: usize) -> Option<&mut T> {
		self.dense.get_mut(i)
	}

	pub fn add_object(&mut self, component: T, e: &Entity) {
		if e.id >= self.sparse.len() {
			self.sparse.resize(e.id + 1, None);
		}

		if self.sparse[e.id].is_some() {
			return;
		}

		let idx = self.dense.len();

		self.sparse[e.id] = Some(idx);
		self.dense.push(component);
		self.dense_entities.push(e.id);
	}

	pub fn delete_object(&mut self, e: &Entity) {
		let Some(idx) = self.get_index(e) else {
			return;
		};

		let last_idx = self.dense.len() - 1;

		self.dense.swap_remove(idx);
		self.dense_entities.swap_remove(idx);

		self.sparse[e.id] = None;

		if idx != last_idx {
			let moved_entity = self.dense_entities[idx];
			self.sparse[moved_entity] = Some(idx);
		}
	}
}
impl<T: Component + 'static> ComponentBlock for SparseSet<T> {
	fn as_any(&self) -> &dyn Any{
		self
	}

	fn as_any_mut(&mut self) -> &mut dyn Any {
		self
	}

	fn get_comp_index(&self, e: &Entity) -> Option<usize> {
		let idx = e.id;

		if idx >= self.sparse.len() {
			return None;
		}

		self.sparse[idx]
	}

	fn delete_comp(&mut self, e: &Entity) {
		let Some(idx) = self.get_index(e) else {
			return;
		};

		let last_idx = self.dense.len() - 1;

		self.dense.swap_remove(idx);
		self.dense_entities.swap_remove(idx);

		self.sparse[e.id] = None;

		if idx != last_idx {
			let moved_entity = self.dense_entities[idx];
			self.sparse[moved_entity] = Some(idx);
		}
	}

	fn active_comp(&mut self, e: &Entity) {
		let index = self.get_index(e).unwrap();
		self.dense[index].set_activation(true);
	}

	fn inactive_comp(&mut self, e: &Entity) {
		let index = self.get_index(e).unwrap();
		self.dense[index].set_activation(false);
	}

	fn init() -> Self where Self: Sized {
		Self { sparse: Vec::new(), dense: Vec::new(), dense_entities: Vec::new() }
	}
}