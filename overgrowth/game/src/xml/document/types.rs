//! SDK virtual layout. The game enters the parser through the document.
//! Attributes and child elements are built directly from reader events.
//! The unused protected std::istream extraction slot is outside the API.
use super::*;
use std::ptr::null;

unsafe extern "C" fn cast<const KIND: i32>(p: Link) -> Link {
    unsafe { if (*p).kind == KIND { p } else { null_mut() } }
}

unsafe extern "C" fn release_attr(a: *mut Attribute) {
    unsafe {
        (*a).name.release();
        (*a).value.release();
    }
}

unsafe extern "C" fn delete_attr(a: *mut Attribute) {
    unsafe {
        release_attr(a);
        release(a.cast(), size_of::<Attribute>());
    }
}

unsafe fn visit(visitor: Ptr, slot: usize, p: Link) -> bool {
    type Call = unsafe extern "C" fn(Ptr, Link) -> bool;
    unsafe { visitor.cast::<*const Call>().read().add(slot).read()(visitor, p) }
}

unsafe extern "C" fn accept(p: Link, visitor: Ptr) -> bool {
    unsafe {
        let (enter, exit) = match (*p).kind {
            DOC => (visit(visitor, 2, p), 3),
            ELEMENT => {
                type Enter = unsafe extern "C" fn(Ptr, Link, *mut Attribute) -> bool;
                let enter = visitor.cast::<*const Enter>().read().add(4).read();
                (enter(visitor, p, next(sentinel(p))), 5)
            }
            DECL => return visit(visitor, 6, p),
            TEXT => return visit(visitor, 7, p),
            COMMENT => return visit(visitor, 8, p),
            _ => return visit(visitor, 9, p),
        };
        if enter {
            let mut child = (*p).first;
            while !child.is_null() {
                if !accept(child, visitor) {
                    break;
                }
                child = (*child).next;
            }
        }
        visit(visitor, exit, p)
    }
}

const fn slots(doc: bool) -> [*const (); 19] {
    let projections = [
        cast::<DOC> as *const (),
        cast::<ELEMENT> as *const (),
        cast::<COMMENT> as *const (),
        cast::<OTHER> as *const (),
        cast::<TEXT> as *const (),
        cast::<DECL> as *const (),
    ];
    let mut methods = [null(); 19];
    methods[0] = destroy as *const ();
    methods[1] = delete as *const ();
    methods[2] = file::print as *const ();
    if doc {
        methods[3] = file::parse_document as *const ();
    }
    let mut i = 0;
    while i < 6 {
        methods[4 + i] = projections[i];
        methods[10 + i] = projections[i];
        i += 1;
    }
    methods[16] = duplicate as *const ();
    methods[17] = accept as *const ();
    methods
}

#[allow(dead_code)]
mod base {
    crate::class::root_class!("9TiXmlBase"; std::ptr::null::<()>(),std::ptr::null::<()>(),std::ptr::null::<()>(),std::ptr::null::<()>());
}

#[allow(dead_code)]
mod node {
    crate::class::derived_class!("9TiXmlNode", crate::xml::document::types::base::INFO; @table 19, super::slots(false));
}
mod attribute {
    crate::class::derived_class!("14TiXmlAttribute", crate::xml::document::types::base::INFO;
    super::release_attr, super::delete_attr, super::file::print_attribute, std::ptr::null::<()>());
}
pub(super) const ATTRIBUTE: *const () = attribute::VIRTUALS;

macro_rules! kinds{
    ($($kind:ident => $name:ident, $id:literal;)+)=>{
        $(mod $name {crate::class::derived_class!($id, crate::xml::document::types::node::INFO; @table 19, super::slots(super::$kind==super::DOC));})+
        pub(super) fn table(kind:i32)->*const () {
            match kind { $($kind=>$name::VIRTUALS,)+ _=>unreachable!() }
        }
    };
}
kinds! {
    DOC=>document,"13TiXmlDocument";
    ELEMENT=>element,"12TiXmlElement";
    COMMENT=>comment,"12TiXmlComment";
    OTHER=>unknown,"12TiXmlUnknown";
    TEXT=>text,"9TiXmlText";
    DECL=>declaration,"16TiXmlDeclaration";
}
