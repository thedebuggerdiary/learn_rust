fn main() {
    cc::Build::new()
        .file("clib/mathutils.c")
        .compile("mathutils");
}
