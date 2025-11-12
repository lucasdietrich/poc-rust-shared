use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, LitInt};

/// Generates an `even` function that checks if numbers are even up to the specified limit `M`.
#[proc_macro]
pub fn generate_even_fn(input: TokenStream) -> TokenStream {
    use quote::format_ident;

    let limit = parse_macro_input!(input as LitInt);
    let limit_value: u32 = limit.base10_parse().unwrap();
    let chunk_size = 1000;

    let mut fns = Vec::new();
    let mut dispatch_arms = Vec::new();

    let mut chunk_index = 0_u32;
    let mut start = 0;
    while start <= limit_value {
        let end = (start + chunk_size - 1).min(limit_value);
        let fn_name = format_ident!("even_chunk_{}", chunk_index);

        // Each small function
        let mut arms = Vec::new();
        for i in start..=end {
            let is_even = i % 2 == 0;
            arms.push(quote! { #i => #is_even, });
        }

        fns.push(quote! {
            fn #fn_name(n: u32) -> bool {
                match n {
                    #(#arms)*
                    _ => panic!("out of range in chunk {}", #chunk_index),
                }
            }
        });

        // Top-level dispatcher
        dispatch_arms.push(quote! {
            #start..=#end => #fn_name(n),
        });

        chunk_index += 1;
        start += chunk_size;
    }

    let expanded = quote! {
        #(#fns)*

        pub fn even(n: u32) -> bool {
            match n {
                #(#dispatch_arms)*
                _ => panic!("Number {} is out of range, max supported is {}", n, #limit_value),
            }
        }
    };

    expanded.into()
}
