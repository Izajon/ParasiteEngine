pub struct Protected<T>{
	value: T,
	is_locked: bool
}
impl<T> Protected<T>{
	pub fn new(value: T) -> Self {
		Self { value, is_locked: false }
	}
	pub fn get(&self) -> &T{
		&self.value
	}
	pub fn set(&mut self, v: T) -> Result<(), &'static str>{
		if self.is_locked{return Err("value locked");}
		self.value = v;
		Ok(())
	}
	pub fn lock(&mut self){self.is_locked = true;}
}