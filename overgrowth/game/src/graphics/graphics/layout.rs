//! Program-specific vertex attribute and array state shared by the model cache.
use crate::view::nodes::{Array, Entries, Int, Plain, Text, record};

record!(Attribute,56,{name:Text,binding:Int,size:Int,kind:Int,normalized:Plain<u8>,offset:Int});
record!(Vao,40,{handle:Int,locations:Array<4>,enabled:Int});
record!(Layout,96,{
    attributes:Entries<Attribute>,divisors:Array<4>,
    arrays:Entries<Vao>,programs:Array<8>,
});
