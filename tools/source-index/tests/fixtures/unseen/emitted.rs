// What the index cannot read, asserted unseen by tests/index.rs.
macro_rules! stateless {
    ($t:ty) => {
        impl Node for $t {
            fn layout(&mut self) {}
        }
    };
}

fn emit(name: &Ident) -> TokenStream {
    quote! {
        impl ::fulgurite::widget::Node for #name {}
    }
}

impl Node for Leaf {
    fn paint(&self) {}
    fulgurite::leaf_common!(Leaf, 0);
}

impl<T: Widget> Node for T {}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));
