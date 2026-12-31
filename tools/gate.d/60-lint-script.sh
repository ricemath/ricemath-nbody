step "Lint script: tools/lint.sh, its test and the run for all languages"
LT=$(mktemp -d)
trap 'rm -rf "$LT"' EXIT
mkdir -p "$LT/bin" "$LT/repo/tools" "$LT/repo/go" "$LT/repo/fortran/src"
for tool in gofmt go golangci-lint gfortran; do
  printf '#!/bin/sh\n[ "${tool_%s-}" = fail ] && exit 1\nexit 0\n' "$tool" > "$LT/bin/$tool"
  chmod +x "$LT/bin/$tool"
done
# The fake tools above are the only linters on this PATH.
mkdir -p "$LT/sys"
for tool in sh git cut sort grep mktemp rm sed cat touch dirname env; do ln -s "$(command -v "$tool")" "$LT/sys/$tool"; done
LP="$LT/bin:$LT/sys"
cp tools/lint.sh "$LT/repo/tools/lint.sh"
(
  cd "$LT/repo"
  git init -q .
  : > go/a.go; : > fortran/src/a.f90
  git add -A
  git -c user.name=t -c user.email=t@example.invalid commit -q -m base
  git update-ref refs/remotes/origin/main HEAD
  run() { env HOME="$LT" PATH="$LP" "$@" sh tools/lint.sh; }
  out=$(run) || { echo "lint test: a clean branch must pass"; exit 1; }
  case $out in *lint:*) echo "lint test: a clean branch must name no language"; exit 1 ;; esac
  : > fortran/src/b.f90
  out=$(run) || { echo "lint test: a new file must pass"; exit 1; }
  [ "$out" = "lint: fortran is done" ] || { echo "lint test: only fortran must be linted, got: $out"; exit 1; }
  if out=$(run tool_gfortran=fail); then echo "lint test: a finding must exit 1"; exit 1; fi
  case $out in *"lint: fortran has findings"*) ;; *) echo "lint test: the finding must name fortran"; exit 1 ;; esac
  rm "$LT/bin/gfortran"
  if out=$(run); then echo "lint test: a missing tool must fail"; exit 1; fi
  case $out in *"required tool gfortran"*) ;; *) echo "lint test: the missing tool must be named"; exit 1 ;; esac
)
sh tools/lint.sh --list
