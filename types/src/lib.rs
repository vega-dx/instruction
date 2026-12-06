use proc_macro2::TokenStream;
use quote::quote;

#[derive(Debug)]
pub enum DisplayFormat {
    Invalid,
    RdImmOfRs1,
    RdRs1Imm,
    RdRs1Rs2,
    Rs2ImmOfRs1,
}

impl Default for DisplayFormat {
    fn default() -> Self {
        Self::Invalid
    }
}

impl DisplayFormat {
    #[must_use]
    pub fn from_assembly(assembly: &str) -> Self {
        match assembly {
            "rd , imm12 (rs1)" => Self::RdImmOfRs1,
            "rd , rs1 , imm12" => Self::RdRs1Imm,
            "rd , rs1 , rs2" => Self::RdRs1Rs2,
            "rs2 , imm12split (rs1)" => Self::Rs2ImmOfRs1,
            _ => panic!("unknown DisplayFormat '{assembly}'"),
        }
    }
}

impl quote::ToTokens for DisplayFormat {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            Self::Invalid => panic!("invalid display format"),
            Self::RdImmOfRs1 => tokens.extend(quote!(DisplayFormat::RdImmOfRs1)),
            Self::RdRs1Imm => tokens.extend(quote!(DisplayFormat::RdRs1Imm)),
            Self::RdRs1Rs2 => tokens.extend(quote!(DisplayFormat::RdRs1Rs2)),
            Self::Rs2ImmOfRs1 => tokens.extend(quote!(DisplayFormat::Rs2ImmOfRs1)),
        }
    }
}
