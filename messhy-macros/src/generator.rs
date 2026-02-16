use crate::parse::{ServiceDefinition, ServiceMethod};
use proc_macro2::TokenStream;
use quote::quote;

/// Generate the complete service implementation
pub fn generate_service(def: &ServiceDefinition) -> TokenStream {
    let request_enum = generate_request_enum(def);
    let response_enum = generate_response_enum(def);
    let trait_definition = generate_trait_definition(def);
    let service_impl = generate_service_impl(def);

    quote! {
        #request_enum
        #response_enum
        #trait_definition
        #service_impl
    }
}

/// Generate the Request enum
fn generate_request_enum(def: &ServiceDefinition) -> TokenStream {
    let request_name = &def.request_name;
    let variants: Vec<_> = def
        .methods
        .iter()
        .map(|method| {
            let variant_name = &method.variant_name;

            if method.params.is_empty() {
                quote! { #variant_name }
            } else {
                let fields: Vec<_> = method
                    .params
                    .iter()
                    .map(|param| {
                        let name = &param.name;
                        let ty = &param.ty;
                        quote! { #name: #ty }
                    })
                    .collect();

                quote! { #variant_name { #(#fields),* } }
            }
        })
        .collect();

    // Generate constructor methods that mirror the trait methods
    let constructor_methods: Vec<_> = def
        .methods
        .iter()
        .map(|method| {
            let method_name = &method.name;
            let variant_name = &method.variant_name;

            if method.params.is_empty() {
                quote! {
                    pub fn #method_name() -> Self {
                        Self::#variant_name
                    }
                }
            } else {
                let params: Vec<_> = method
                    .params
                    .iter()
                    .map(|param| {
                        let name = &param.name;
                        let ty = &param.ty;
                        quote! { #name: #ty }
                    })
                    .collect();

                let param_names: Vec<_> = method.params.iter().map(|p| &p.name).collect();

                quote! {
                    pub fn #method_name(#(#params),*) -> Self {
                        Self::#variant_name { #(#param_names),* }
                    }
                }
            }
        })
        .collect();

    quote! {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub enum #request_name {
            #(#variants),*
        }

        impl #request_name {
            #(#constructor_methods)*
        }
    }
}

/// Generate the Response enum
fn generate_response_enum(def: &ServiceDefinition) -> TokenStream {
    let response_name = &def.response_name;
    let variants: Vec<_> = def
        .methods
        .iter()
        .map(|method| {
            let variant_name = &method.variant_name;
            let return_type = &method.return_type;

            quote! { #variant_name(#return_type) }
        })
        .collect();

    quote! {
        #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub enum #response_name {
            #(#variants),*,
            Error(String),
        }
    }
}

/// Generate the trait definition with method signatures
fn generate_trait_definition(def: &ServiceDefinition) -> TokenStream {
    let trait_name = &def.trait_name;
    let methods: Vec<_> = def
        .methods
        .iter()
        .map(|method| generate_trait_method_signature(method))
        .collect();

    quote! {
        trait #trait_name {
            #(#methods)*
        }
    }
}

/// Generate a single trait method signature
fn generate_trait_method_signature(method: &ServiceMethod) -> TokenStream {
    let method_name = &method.name;
    let return_type = &method.return_type;

    if method.params.is_empty() {
        quote! {
            fn #method_name(&mut self, meta: RequestMeta) -> #return_type;
        }
    } else {
        let param_fields: Vec<_> = method
            .params
            .iter()
            .map(|param| {
                let name = &param.name;
                let ty = &param.ty;
                quote! { #name: #ty }
            })
            .collect();

        quote! {
            fn #method_name(&mut self, #(#param_fields),*, meta: RequestMeta) -> #return_type;
        }
    }
}

/// Generate the Service trait implementation
fn generate_service_impl(def: &ServiceDefinition) -> TokenStream {
    let service_name = &def.service_name;
    let request_name = &def.request_name;
    let response_name = &def.response_name;

    let match_arms: Vec<_> = def
        .methods
        .iter()
        .map(|method| generate_match_arm(method, request_name, response_name))
        .collect();

    quote! {
        impl Service for #service_name {
            type Request = #request_name;
            type Response = #response_name;

            fn handle_request(&mut self, request: Self::Request, meta: RequestMeta) -> Self::Response {
                match request {
                    #(#match_arms)*
                }
            }
        }
    }
}

/// Generate a match arm for dispatching a request to a method
fn generate_match_arm(
    method: &ServiceMethod,
    request_name: &syn::Ident,
    response_name: &syn::Ident,
) -> TokenStream {
    let method_name = &method.name;
    let variant_name = &method.variant_name;

    if method.params.is_empty() {
        quote! {
            #request_name::#variant_name => {
                let result = self.#method_name(meta);
                #response_name::#variant_name(result)
            }
        }
    } else {
        let param_names: Vec<_> = method.params.iter().map(|p| &p.name).collect();

        quote! {
            #request_name::#variant_name { #(#param_names),* } => {
                let result = self.#method_name(#(#param_names),*, meta);
                #response_name::#variant_name(result)
            }
        }
    }
}
