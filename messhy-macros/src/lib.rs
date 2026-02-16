mod generator;
mod parse;

use proc_macro::TokenStream;
use syn::parse_macro_input;

use generator::generate_service;
use parse::ServiceDefinition;

/// Procedural macro to generate service Request/Response enums and boilerplate from a trait.
///
/// Usage:
/// ```rust
/// #[service]
/// trait MyService {
///     fn method_one(param: Type) -> ReturnType;
///     fn method_two() -> ReturnType2;
/// }
/// ```
///
/// This will generate:
/// - `MyServiceRequest` enum with variants for each method
/// - `MyServiceResponse` enum with variants for each method's return type
/// - A trait definition with methods that include a `RequestMeta` parameter
/// - An impl of the `Service` trait for `MyServiceService`
///
/// The macro separates concerns into:
/// - **parse.rs**: Parses the trait definition into a ServiceDefinition struct
/// - **generator.rs**: Generates the final code from the ServiceDefinition
/// - **lib.rs**: Ties everything together as the proc macro entry point
#[proc_macro_attribute]
pub fn service(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::ItemTrait);

    // Parse the trait into our intermediate representation
    let service_def = ServiceDefinition::from_trait(input);

    // Generate the output code
    let expanded = generate_service(&service_def);

    TokenStream::from(expanded)
}
