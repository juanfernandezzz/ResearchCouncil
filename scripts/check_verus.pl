# Lo que Verus demuestra y lo que la app compila es el mismo texto (ADR-0015). Falla si en crates/verificado:
#   - algo de Verus queda a la vista de la app, o código que corre queda a la vista solo de Verus;
#   - una función no lleva verus_spec, porque Verus la saltaría sin avisar;
#   - la compilación normal trae alguna dependencia, o un crate enciende la función «verus».
use strict;
use warnings;

my $par = qr/(\((?:[^()]++|(?-1))*+\))/;
my $llave = qr/(\{(?:[^{}]++|(?-1))*+\})/;

sub faltas {
    my ($t) = @_;
    my @f;
    # Comentarios y literales, en una pasada: una llave dentro de un literal descuadraría los bloques.
    $t =~ s{//[^\n]*|"(?:\\.|[^"\\])*"|'(?:\\[^']+|\\'|[^'\\])'}{}gs;
    # Fuera lo que solo ve Verus, y nada más que eso.
    $t =~ s/#!\[cfg_attr\(verus_only, feature\(proc_macro_hygiene\)\)\]//;
    $t =~ s/#\[cfg\(verus_only\)\]\s*use vstd::prelude::\*;//g;
    $t =~ s/#\[cfg\(verus_only\)\]\s*(?:proof|proof_decl)!\s*$llave//g;
    $t =~ s{#\[cfg\(verus_only\)\]\s*verus!\s*$llave}{
        my $b = $1;
        push @f, 'dentro de verus! hay una función que no es spec ni proof'
            if $b =~ /^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:(?:exec|const|unsafe|async)\s+)*fn\b/m;
        ''
    }ge;
    $t =~ s/#\[cfg_attr\(verus_only,\s*verus_spec(?:$par)?\)\]/\@demostrada/g;
    $t =~ s/\@demostrada\s*(?:#\[allow\([\w:, ]+\)\]\s*)*(?:pub\s+)?fn\b//g;
    push @f, "la función $1 no lleva verus_spec" while $t =~ /\bfn\s+(\w+)/g;
    push @f, "«$1» no va: lo que ve Verus y lo que ve la app serían distintos"
        while $t =~ /\b(cfg\w*|verus\w*|verifier|vstd|macro_rules|include\w*|mod)\b/g;
    return @f;
}

# La comprobación se prueba a sí misma.
my $bien = "#[cfg_attr(verus_only, verus_spec(r => ensures r == 1))]\npub fn a() -> u8 {\n    1\n}\n";
die "la comprobación no funciona: rechaza lo correcto\n" if faltas($bien);
for my $mal (
    "pub fn b() {}\n",
    "#[cfg(not(verus_only))]\n$bien",
    "#[cfg(verus_only)]\n$bien",
    "#[cfg(verus_only)]\nverus! {\npub fn c() {}\n}\n",
    "use vstd::prelude::*;\n",
    "#[cfg(verus_only)]\nproof! { seq!['{', '{'] }\nfn d() {}\n#[cfg(verus_only)]\nproof! { seq!['}', '}'] }\n",
) {
    die "la comprobación no funciona: deja pasar\n$mal" unless faltas("$bien$mal");
}

my @mal;
for my $f (grep { !m{^crates/verificado/(?:Cargo\.toml|src/lib\.rs)$} } split /\0/, `git ls-files -z crates/verificado`) {
    push @mal, "file=${f}::esta comprobación no lee este archivo: el código demostrado va en src/lib.rs";
}
open my $h, '<:raw', 'crates/verificado/src/lib.rs' or die "no se pudo leer crates/verificado/src/lib.rs\n";
my $texto = do { local $/; <$h> };
push @mal, map { "file=crates/verificado/src/lib.rs::$_" } faltas($texto);

my @arbol = `cargo tree --locked -p verificado -e normal,build --target all --prefix none`;
die "cargo tree falló\n" if $? || !@arbol;
shift @arbol;
push @mal, map { chomp; "file=crates/verificado/Cargo.toml::la app compilaría $_" } @arbol;

my $consumo = `cargo tree --locked --workspace -e features --target all -i verificado`;
die "cargo tree falló\n" if $? || !$consumo;
push @mal, 'file=Cargo.toml::un crate enciende la función «verus» de verificado, y la app compilaría vstd'
    if $consumo =~ /^\W*verificado feature "verus"/m;

print "::error $_\n" for @mal;
exit(@mal ? 1 : 0);
