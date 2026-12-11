# M100/T100.34, R-o-platform-3, rule 22 (tier: build). The compiler holds
# the family: `hot::Refusals`' fields are private to the `hot` module, so
# an install that writes the swap's record (which decides the reload bar's
# header) does not compile; `Refusals::installed` is its only write.
CHECK='cargo check -q -p fulgurite-winit --features hot'
EXPECT='field `swap` of struct `hot::Refusals` is private'
plant() {
    replace crates/fulgurite-winit/src/lib.rs '            hot.refusals.installed(refused);
        }' '            hot.refusals.swap = refused;
        }'
}
