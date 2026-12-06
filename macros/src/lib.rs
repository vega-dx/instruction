extern crate proc_macro;

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use types::DisplayFormat;

enum ImmediateType {
    Imm12,
}

#[proc_macro]
pub fn instructions(stream: TokenStream) -> TokenStream {
    let mut decoders = quote!();
    let mut decoder_names = Vec::new();
    let mut upper_mnemonics = Vec::new();
    let mut lower_mnemonics = Vec::new();

    let mut stream = stream.into_iter();
    loop {
        let Some(raw_mask) = stream.next() else {
            break;
        };

        let mask = u32::from_str_radix(raw_mask.to_string().trim_prefix("0x"), 16).unwrap();
        let r#match =
            u32::from_str_radix(&stream.nth(1).unwrap().to_string().trim_prefix("0x"), 16).unwrap();
        let mut format = Vec::new();
        stream.next().unwrap();
        while let Some(token) = stream.next() {
            if token.to_string() == ";" {
                break;
            }

            format.push(token.clone());
        }

        let mnemonic = format.remove(0).to_string();
        let mut chars = mnemonic.clone().into_chars();
        let mut capitalized = String::new();
        capitalized.push_str(&chars.next().unwrap().to_uppercase().to_string());
        capitalized.extend(chars);
        let capitalized = format_ident!("{capitalized}");
        lower_mnemonics.push(mnemonic.clone());
        upper_mnemonics.push(capitalized.clone());

        let mut has_rd = false;
        let mut has_rs1 = false;
        let mut has_rs2 = false;
        let mut immediate = None;

        let mut operands = Vec::new();

        for token in &format {
            match token.to_string().as_str() {
                "rd" => {
                    assert!(!has_rd, "multiple rd detected");
                    has_rd = true;
                    operands.push(quote!(rd: Some(Self::parse_rd(raw)),));
                }
                "rs1" | "(rs1)" => {
                    assert!(!has_rs1, "multiple rs1 detected");
                    has_rs1 = true;
                    operands.push(quote!(rs1: Some(Self::parse_rs1(raw)),));
                }
                "rs2" => {
                    assert!(!has_rs2, "multiple rs2 detected");
                    has_rs2 = true;
                    operands.push(quote!(rs2: Some(Self::parse_rs2(raw)),));
                }
                "imm12" => {
                    assert!(immediate.is_none(), "multiple immediate types detected");
                    immediate = Some(ImmediateType::Imm12);
                    operands.push(quote!(imm: Some(Self::parse_imm12(raw)),));
                }
                "imm12split" => {
                    assert!(immediate.is_none(), "multiple immediate types detected");
                    immediate = Some(ImmediateType::Imm12);
                    operands.push(quote!(imm: Some(Self::parse_imm12split(raw)),));
                }
                "," => (),
                _ => panic!("unhandled token {}", token.to_string()),
            }
        }

        let format = format
            .into_iter()
            .map(|token| token.to_string())
            .collect::<Vec<_>>()
            .join(" ");

        let display_format = DisplayFormat::from_assembly(format.as_str());

        let decoder_name = format_ident!("try_decode_{mnemonic}");
        decoder_names.push(decoder_name.clone());

        decoders = quote!(
            #decoders

            fn #decoder_name(raw: u32) -> Option<Self> {
                if raw & #mask != #r#match {
                    return None
                }

                Some(Self {
                    raw,
                    opcode: Opcode::#capitalized,
                    display_format: #display_format,
                    #(#operands)*
                    ..Default::default()
                })
            }
        )
    }

    quote!(
        #[derive(Debug)]
        pub enum Opcode {
            Invalid,
            #(#upper_mnemonics),*
        }

        impl Default for Opcode {
            fn default() -> Self {
                Self::Invalid
            }
        }

        impl std::fmt::Display for Opcode {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::Invalid => panic!("invalid opcode"),
                    #(Self::#upper_mnemonics => f.write_str(#lower_mnemonics)),*
                }
            }
        }

        impl super::Instruction {
            #[must_use]
            pub fn decode(raw: u32) -> Option<Self> {
                None
                #(.or(Self::#decoder_names(raw)))*
            }

            #decoders
        }
    )
    .into()
}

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
