step "repository basics: files, versions, workflows, links, words, package"
python3 -I tools/parts.py --write
python3 -I tools/bibliography.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file of the C library"
cargo build --offline --locked --release -p ricemath-quad-capi
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-quad-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_quad_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_quad_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_quad_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
    $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_quad_capi) \
    -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > /dev/null
