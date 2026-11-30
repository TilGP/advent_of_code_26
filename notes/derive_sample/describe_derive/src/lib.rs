use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, parse_quote, Data, DeriveInput, Fields};

/// Entry point. Called by the compiler for every `#[derive(Describe)]`.
/// Receives the item's tokens and returns the tokens of the generated impl.
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    // Parse the raw tokens into a syntax tree.
    let input = parse_macro_input!(input as DeriveInput);

    // Errors become compile errors pointing at the user's code.
    match expand(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn expand(input: DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let name_str = name.to_string();

    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            name,
            "Describe can only be derived for structs",
        ));
    };

    // Build the body of `describe()` depending on the struct's shape.
    let body = match &data.fields {
        // struct Point { x: i32, y: i32 }  ->  "Point { x=1, y=2 }"
        Fields::Named(fields) => {
            let exprs = fields.named.iter().map(|field| {
                let ident = field.ident.as_ref().expect("named fields have idents");
                let label = ident.to_string();
                // `#ident` splices the identifier in; `self.#ident` becomes `self.x`.
                quote! { ::std::format!("{}={:?}", #label, self.#ident) }
            });
            quote! {
                let parts: ::std::vec::Vec<::std::string::String> = ::std::vec![#(#exprs),*];
                ::std::format!("{} {{ {} }}", #name_str, parts.join(", "))
            }
        }
        // struct Pair(i32, String)  ->  "Pair(7, \"seven\")"
        Fields::Unnamed(fields) => {
            let exprs = (0..fields.unnamed.len()).map(|i| {
                let index = syn::Index::from(i); // `self.0`, `self.1`, ...
                quote! { ::std::format!("{:?}", self.#index) }
            });
            quote! {
                let parts: ::std::vec::Vec<::std::string::String> = ::std::vec![#(#exprs),*];
                ::std::format!("{}({})", #name_str, parts.join(", "))
            }
        }
        // struct Marker;  ->  "Marker"
        Fields::Unit => quote! { ::std::string::String::from(#name_str) },
    };

    // Generic structs: every type parameter must implement Debug, because we
    // format fields with {:?}. Add that bound to the generated impl.
    let mut generics = input.generics.clone();
    for param in generics.type_params_mut() {
        param.bounds.push(parse_quote!(::std::fmt::Debug));
    }
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics ::describe::Describe for #name #ty_generics #where_clause {
            fn describe(&self) -> ::std::string::String {
                #body
            }
        }
    })
}
