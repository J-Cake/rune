use crate::hash::{Hash, ToTypeHash};

pub trait Protocol {
    fn hash(&self) -> Hash;
    fn name(&self) -> &'static str;
}

macro_rules! protocol {
    ($(
        $(#[doc = $outer_doc:literal])*
        const $proto:ident = impl Protocol {
            $(method = $method:expr,)?
            hash = $hash:expr,
            $(repr = $repr:expr,)?
            $(#[doc = $doc:expr])*
        };
    )*) => {
        $(
            pub const $proto: Proto = Proto {
                name: stringify!($proto),
                hash: Hash($hash)
            };
        )*
    }
}

pub struct Proto {
    pub hash: Hash,
    pub name: &'static str,
}

impl Protocol for Proto {
    fn hash(&self) -> Hash {
        self.hash
    }
    fn name(&self) -> &'static str {
        self.name
    }
}

protocol! {
    /// The function to access a field.
    const GET = impl Protocol {
        hash = 0x504007af1a8485a4u64,
        repr = "let $out = $value",
    };

    /// The function to set a field.
    const SET = impl Protocol {
        hash = 0x7d13d47fd8efef5au64,
        repr = "$value = $input",
    };

    /// The function to access an index.
    const INDEX_GET = impl Protocol {
        hash = 0xadb5b27e2a4d2decu64,
        repr = "let $out = $value[index]",
    };

    /// The function to set an index.
    const INDEX_SET = impl Protocol {
        hash = 0x162943f7bd03ad36u64,
        repr = "$value[index] = $input",
    };

    /// Check two types for partial equality.
    const PARTIAL_EQ = impl Protocol {
        method = "eq",
        hash = 0x4b6bc4701445e318u64,
        repr = "if $value == b { }",
    };

    /// Check two types for total equality.
    const EQ = impl Protocol {
        hash = 0x418f5becbf885806u64,
        repr = "if $value == b { }",
    };

    /// Perform an partial comparison between two values.
    const PARTIAL_CMP = impl Protocol {
        method = "partial_cmp",
        hash = 0x8d4430991253343cu64,
        repr = "if $value < b { }",
    };

    /// The protocol behind the `>` operator.
    const GT = impl Protocol {
        method = "gt",
        hash = 0x29d9486ee6aa98ddu64,
        repr = "if $a > $b { }",
    };

    /// The protocol behind the `>=` operator.
    const GE = impl Protocol {
        method = "ge",
        hash = 0x2bb35b8f086340bu64,
        repr = "if $a >= $b { }",
    };

    /// The protocol behind the `<` operator.
    const LT = impl Protocol {
        method = "lt",
        hash = 0x82cb74423db0a3b6u64,
        repr = "if $a < $b { }",
    };

    /// The protocol behind the `<=` operator.
    const LE = impl Protocol {
        method = "le",
        hash = 0xcba7d52a7ca8c617u64,
        repr = "if $a <= $b { }",
    };

    /// The implementation protocol for the `PartialOrd::max` method.
    const MAX = impl Protocol {
        method = "max",
        hash = 0xca63c8386a41c812u64,
        repr = "$a.max($b)",
    };

    /// The implementation protocol for the `PartialOrd::min` method.
    const MIN = impl Protocol {
        method = "min",
        hash = 0x454f2aabc9d16509u64,
        repr = "$a.min($b)",
    };

    /// Perform an total comparison between two values.
    const CMP = impl Protocol {
        method = "cmp",
        hash = 0x240f1b75466cd1a3u64,
        repr = "if $value < b { }",
    };

    /// The protocol for the unary negation operation.
    const NEG = impl Protocol {
        hash = 0x9ffb490461f68150u64,
        repr = "let $out = -$value",
    };

    /// The protocol for the unary not operation.
    const NOT = impl Protocol {
        hash = 0xea93fbfca4da3b36u64,
        repr = "let $out = !$value",
    };

    /// The protocol for the addition operation.
    const ADD = impl Protocol {
        hash = 0xe4ecf51fa0bf1076u64,
        repr = "let $out = $value + $b",
    };

    /// The protocol for the addition assign operation.
    const ADD_ASSIGN = impl Protocol {
        hash = 0x42451ccb0a2071a9u64,
        repr = "$value += $b",
    };

    /// The protocol for the subtraction operation.
    const SUB = impl Protocol {
        hash = 0x6fa86a5f18d0bf71u64,
        repr = "let $out = $value - $b",
    };

    /// The protocol for the subtraction assign operation.
    const SUB_ASSIGN = impl Protocol {
        hash = 0x5939bb56a1415284u64,
        repr = "$value -= $b",
    };

    /// The protocol for the multiply operation.
    const MUL = impl Protocol {
        hash = 0xb09e99dc94091d1cu64,
        repr = "let $out = $value * $b",
    };

    /// The protocol for the multiply assign operation.
    const MUL_ASSIGN = impl Protocol {
        hash = 0x29a54b727f980ebfu64,
        repr = "$value *= $b",
    };

    /// The protocol for the division operation.
    const DIV = impl Protocol {
        hash = 0xf26d6eea1afca6e8u64,
        repr = "let $out = $value / $b",
    };

    /// The protocol for the division assign operation.
    const DIV_ASSIGN = impl Protocol {
        hash = 0x4dd087a8281c04e6u64,
        repr = "$value /= $b",
    };

    /// The protocol for the remainder operation.
    const REM = impl Protocol {
        hash = 0x5c6293639c74e671u64,
        repr = "let $out = $value % $b",
    };

    /// The protocol for the remainder assign operation.
    const REM_ASSIGN = impl Protocol {
        hash = 0x3a8695980e77baf4u64,
        repr = "$value %= $b",
    };

    /// The protocol for the bitwise and operation.
    const BIT_AND = impl Protocol {
        hash = 0x0e11f20d940eebe8u64,
        repr = "let $out = $value & $b",
    };

    /// The protocol for the bitwise and assign operation.
    const BIT_AND_ASSIGN = impl Protocol {
        hash = 0x95cb1ba235dfb5ecu64,
        repr = "$value &= $b",
    };

    /// The protocol for the bitwise xor operation.
    const BIT_XOR = impl Protocol {
        hash = 0xa3099c54e1de4cbfu64,
        repr = "let $out = $value ^ $b",
    };

    /// The protocol for the bitwise xor assign operation.
    const BIT_XOR_ASSIGN = impl Protocol {
        hash = 0x01fa9706738f9867u64,
        repr = "$value ^= $b",
    };

    /// The protocol for the bitwise or operation.
    const BIT_OR = impl Protocol {
        hash = 0x05010afceb4a03d0u64,
        repr = "let $out = $value | $b",
    };

    /// The protocol for the bitwise or assign operation.
    const BIT_OR_ASSIGN = impl Protocol {
        hash = 0x606d79ff1750a7ecu64,
        repr = "$value |= $b",
    };

    /// The protocol for the bitwise shift left operation.
    const SHL = impl Protocol {
        hash = 0x6845f7d0cc9e002du64,
        repr = "let $out = $value << $b",
    };

    /// The protocol for the bitwise shift left assign operation.
    const SHL_ASSIGN = impl Protocol {
        hash = 0xdc4702d0307ba27bu64,
        repr = "$value <<= $b",
    };

    /// The protocol for the bitwise shift right operation.
    const SHR = impl Protocol {
        hash = 0x6b485e8e6e58fbc8u64,
        repr = "let $out = $value >> $b",
    };

    /// The protocol for the bitwise shift right assign operation.
    const SHR_ASSIGN = impl Protocol {
        hash = 0x61ff7c46ff00e74au64,
        repr = "$value >>= $b",
    };

    /// Protocol function used by template strings.
    const DISPLAY_FMT = impl Protocol {
        hash = 0x811b62957ea9d9f9u64,
        repr = "format!(\"{}\", $value)",
    };

    /// Protocol function used by custom debug impls.
    const DEBUG_FMT = impl Protocol {
        hash = 0x4064e3867aaa0717u64,
        repr = "format!(\"{:?}\", $value)",
    };

    /// Function used to convert an argument into an iterator.
    const INTO_ITER = impl Protocol {
        hash = 0x15a85c8d774b4065u64,
        repr = "for item in $value { }",
    };

    /// The function to call to continue iteration.
    const NEXT = impl Protocol {
        method = "next",
        hash = 0xc3cde069de2ba320u64,
        repr = "let $out = $value.next()",
    };

    /// The function to call to continue iteration at the nth element.
    const NTH = impl Protocol {
        method = "nth",
        hash = 0x6704550736c82a58u64,
        repr = "let $out = $value.nth(index)",
    };

    /// The function to call to continue iteration at the nth element from the back.
    const NTH_BACK = impl Protocol {
        method = "nth_back",
        hash = 0x4885ca2fd53a08c8u64,
    };

    /// Protocol used when getting the size hint of an iterator.
    const SIZE_HINT = impl Protocol {
        method = "size_hint",
        hash = 0x1a7b50baabc6e094u64,
        repr = "let $out = $value.size_hint()",
    };

    /// Protocol used when getting the exact length of an iterator.
    const LEN = impl Protocol {
        method = "len",
        hash = 0x52dd3b9489d39c42u64,
        repr = "let $out = $value.len()",
    };

    /// Get the next value from the back of the iterator.
    const NEXT_BACK = impl Protocol {
        method = "next_back",
        hash = 0x91149fef42c0a8aeu64,
        repr = "let $out = $value.next_back()",
    };

    /// Function used to convert an argument into a future.
    const INTO_FUTURE = impl Protocol {
        hash = 0x596e6428deabfda2u64,
        repr = "$value.await",
    };

    /// Coerce a value into a type name.
    const INTO_TYPE_NAME = impl Protocol {
        hash = 0xbffd08b816c24682u64,
    };

    /// Function used to test if a value is a specific variant.
    const IS_VARIANT = impl Protocol {
        hash = 0xc030d82bbd4dabe8u64,
    };

    /// Function used for the question mark operation.
    const TRY = impl Protocol {
        hash = 0x5da1a80787003354u64,
        repr = "value?",
    };

    /// Protocol used when calculating a hash.
    const HASH = impl Protocol {
        hash = 0xf6cf2d9f416cef08u64,
        repr = "let $out = hash($value)",
    };

    /// Protocol used when cloning a value.
    const CLONE = impl Protocol {
        method = "clone",
        hash = 0x2af2c875e36971eu64,
        repr = "let $out = clone($value)",
    };
}
