use syn::{FnArg, ItemTrait, Pat, PatType, ReturnType, TraitItem};

/// Represents a single method parameter
#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: syn::Ident,
    pub ty: Box<syn::Type>,
}

/// Represents a service method
#[derive(Debug, Clone)]
pub struct ServiceMethod {
    pub name: syn::Ident,
    pub variant_name: syn::Ident,
    pub params: Vec<Parameter>,
    pub return_type: Box<syn::Type>,
}

/// Represents the parsed service definition
#[derive(Debug, Clone)]
pub struct ServiceDefinition {
    pub trait_name: syn::Ident,
    pub service_name: syn::Ident,
    pub request_name: syn::Ident,
    pub response_name: syn::Ident,
    pub methods: Vec<ServiceMethod>,
}

impl ServiceDefinition {
    /// Parse a trait definition into a ServiceDefinition
    pub fn from_trait(input: ItemTrait) -> Self {
        let trait_name = input.ident.clone();
        let service_name = syn::Ident::new(&format!("{}Service", trait_name), trait_name.span());
        let request_name = syn::Ident::new(&format!("{}Request", trait_name), trait_name.span());
        let response_name = syn::Ident::new(&format!("{}Response", trait_name), trait_name.span());

        let mut methods = Vec::new();

        for item in &input.items {
            if let TraitItem::Fn(method) = item {
                let method_name = method.sig.ident.clone();
                let variant_name = syn::Ident::new(
                    &to_pascal_case(&method_name.to_string()),
                    method_name.span(),
                );

                // Collect parameters
                let mut params = Vec::new();
                for arg in &method.sig.inputs {
                    if let FnArg::Typed(PatType { pat, ty, .. }) = arg {
                        if let Pat::Ident(pat_ident) = &**pat {
                            params.push(Parameter {
                                name: pat_ident.ident.clone(),
                                ty: ty.clone(),
                            });
                        }
                    }
                }

                // Get return type
                let return_type = match &method.sig.output {
                    ReturnType::Type(_, ty) => ty.clone(),
                    ReturnType::Default => Box::new(syn::parse_quote!(())),
                };

                methods.push(ServiceMethod {
                    name: method_name,
                    variant_name,
                    params,
                    return_type,
                });
            }
        }

        ServiceDefinition {
            trait_name,
            service_name,
            request_name,
            response_name,
            methods,
        }
    }
}

fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect()
}
