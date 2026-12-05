extern crate proc_macro;

use proc_macro::TokenStream;
use quote::{format_ident, quote};

#[proc_macro]
pub fn round_trip_instruction(stream: TokenStream) -> TokenStream {
    let name = format_ident!(
        "round_trip_{}",
        stream.clone().into_iter().next().unwrap().to_string()
    );

    let upgraded = proc_macro2::TokenStream::from(stream);
    let string = upgraded.to_string();

    quote!(
        #[test]
        fn #name() {
            let raw = assemble!(
                #upgraded
            )[0];
            let instruction = Instruction::decode(raw).unwrap();
            assert_eq!(instruction.to_string(), #string);
        }
    )
    .into()
}
