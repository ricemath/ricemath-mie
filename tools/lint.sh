#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
PATH="$JS/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits private to this branch, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new sources below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

require_tools() {
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { echo "required tool $tool is not installed" >&2; return 1; }
    done
}

lint_capi() {
    require_tools gcc g++ clang-tidy cppcheck || return 1
    C_INC="-I capi/include"
    C_HEADERS="capi/include/*.h"
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for f in $C_FILES; do
        gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes \
          -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference \
          -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null || return 1
    done
    for h in $C_HEADERS; do
        echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ - || return 1
    done
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr \
      --std=c99 --quiet $C_INC $C_FILES
}

type_check() {
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    require_tools node tsc || return 1
    for f in $(files wasm '*.js' '*.mjs') $(files tools '*.js' '*.mjs'); do node --check "$f" || return 1; done
    tsc -p tools/lint/tsconfig.lint.json || return 1
    type_check wasm
}

lint_go() {
    require_tools go gofmt gofumpt goimports staticcheck golangci-lint || return 1
    for tool in gofmt gofumpt goimports; do
        out=$("$tool" -l go) || return 1
        [ -z "$out" ] || { printf '%s\n' "$out"; return 1; }
    done
    (cd go && go vet ./...)
    # Tagged cgo analysis needs the C library and stays in the gate.
}

lint_ada() {
    require_tools gnatformat gnatcheck || return 1
    export RICEMATH_ADA_OBJ="$OUT/ada"
    export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
    gnatformat --check -P ada/ricemath_mie.gpr || return 1
    gnatcheck -P ada/ricemath_mie.gpr -rules -from=gnatcheck.rules
}

lint_r() {
    require_tools Rscript || return 1
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    require_tools javac javadoc || return 1
    javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    javac --release 22 -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java') || return 1
    javadoc -quiet -Xdoclint:all -Werror -d "$OUT/javadoc" $(files java 'src/main/*.java')
}

lint_csharp() {
    require_tools dotnet || return 1
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes || return 1
    # Restore framework metadata offline; neither command builds a library.
    dotnet restore csharp/tests/RiceMath.Mie.Tests.csproj --source "$OUT" --nologo -v quiet || return 1
    dotnet format csharp/src/RiceMath.Mie.csproj --verify-no-changes --no-restore || return 1
    dotnet format csharp/tests/RiceMath.Mie.Tests.csproj --verify-no-changes --no-restore
}

lint_fortran() {
    require_tools gfortran || return 1
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostic" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    require_tools cobc || return 1
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    require_tools perlcritic perltidy podchecker diff || return 1
    PERL_FILES=$(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL')
    for f in $PERL_FILES; do
        if [ "${f##*.}" = pm ]; then
            out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; return 1; }
            case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; return 1 ;; esac
        fi
        perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/tidy" || return 1
        diff -u "$f" "$OUT/tidy" || return 1
    done
    perlcritic --profile perl/.perlcriticrc $PERL_FILES
}

lint_matlab() {
    require_tools mh_style mh_lint mh_metric mkoctfile gcc clang-tidy cppcheck || return 1
    mh_style matlab || return 1
    mh_lint matlab || return 1
    mh_metric --ci matlab || return 1
    OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)" || return 1
    M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
    gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow \
      -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef \
      -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" \
      -c matlab/src/mex_core.c -o /dev/null || return 1
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- \
      -std=c99 $M_INC -isystem "$OCT_INC" || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr \
      --std=c99 --quiet $M_INC matlab/src/mex_core.c
}

lint_excel() {
    require_tools tsc eslint prettier || return 1
    tsc -p excel/tsconfig.json --noEmit || return 1
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
      --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
      --types node --typeRoots "$JS/@types" excel/tests/*.test.ts || return 1
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
    prettier --config excel/package.json --check excel
}

lint_excel_xll() {
    require_tools x86_64-w64-mingw32-gcc clang-tidy cppcheck || return 1
    XLL_CC=x86_64-w64-mingw32-gcc
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- \
      --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src \
      -isystem "$("$XLL_CC" -print-sysroot)/usr/x86_64-w64-mingw32/include" || return 1
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 \
      --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
}

lint_kotlin() {
    require_tools javac kotlinc || return 1
    javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/mie/*.java || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/mie/kotlin/*.kt || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/kotlin" -d "$OUT/kotlin-test" kotlin/src/test/kotlin/TestMain.kt
}

lint_php() {
    require_tools php || return 1
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    require_tools swiftc || return 1
    swiftc -frontend -parse -warnings-as-errors $(files swift '*.swift')
}

lint_vb() {
    require_tools dotnet || return 1
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function_name=$(printf '%s' "$language" | tr '-' '_')
    ("lint_$function_name") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
