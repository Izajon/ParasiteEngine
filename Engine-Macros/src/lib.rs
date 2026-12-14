use proc_macro::TokenStream;
use quote::quote;
use syn::{Fields, ItemStruct, parse_macro_input, parse_quote}; 

#[proc_macro_attribute]
pub fn register_component(_attr: TokenStream, item: TokenStream) -> TokenStream{
	let no_active = if _attr.is_empty() {
		false
	} else {
		let option = parse_macro_input!(_attr as syn::Ident);
		if option != "no_active" {
			return syn::Error::new_spanned(
				option,
				"Oczekiwano argumentu `no_active`",
			)
			.to_compile_error()
			.into();
		}
		true
	};

	let mut input = parse_macro_input!(item as ItemStruct);
	let name = &input.ident;

	let block_name = syn::Ident::new(
		&format!("ComponentBlock_{}", name),
		name.span()
	);

	if !no_active{
		match &mut input.fields {
				Fields::Named(fields) => {
					fields.named.push(parse_quote!{
						pub active: ::std::sync::atomic::AtomicBool
					});
				}
				_ => {
					return syn::Error::new_spanned(
					&input,
					"You can only use this macro on structs with named fields",
					)
				.to_compile_error()
				.into();
				}
		}  
	}  

	let expanded = quote! {
		#input

		impl #name{
			pub fn register(wrld: &mut World){
				let block: Box<dyn engine_core::component_system::ComponentBlock> =
            		Box::new(engine_core::sparse_set::SparseSet::<#name>::new());

		        wrld.add_component_block(
        		    std::any::TypeId::of::<#name>(),
            		block,
        		);			
			}
		}
	};

	TokenStream::from(expanded)
}
