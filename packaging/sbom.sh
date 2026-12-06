#!/usr/bin/env bash
# sbom.sh - write the SPDX 2.3 software bill of materials for a release.
#
#   packaging/sbom.sh VERSION SHA256SUMS CREATED OUT
#
# polinrider has no dependencies: [dependencies] in Cargo.toml is empty and
# the binary links only the Rust standard library. So the document names one
# package, polinrider itself, every release file as a file of it with its
# SHA-256 from SHA256SUMS, and the pinned Rust toolchain as its build tool.
# Written here rather than by a scanner so it says exactly that and nothing
# a heuristic guessed. CREATED is the signed tag's date, so the same tag
# always gives the same document.

set -euo pipefail

die() { echo "sbom.sh: $*" >&2; exit 1; }

[[ $# -eq 4 ]] || die "usage: packaging/sbom.sh VERSION SHA256SUMS CREATED OUT"
version=$1 sums=$2 created=$3 out=$4
[[ -f "$sums" ]] || die "no SHA256SUMS at $sums"
[[ "$created" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] \
  || die "CREATED must be YYYY-MM-DDTHH:MM:SSZ, not $created"
root=$(cd "$(dirname "$0")/.." && pwd)
rust=$(sed -n 's/^channel = "\(.*\)"/\1/p' "$root/rust-toolchain.toml")
[[ -n "$rust" ]] || die "no channel in rust-toolchain.toml"
repo=https://github.com/meSingh/polinrider-scanner
tag=v$version

# The release files are what the package generates, not files it contains:
# SPDX 2.3 (7.8) says a package with filesAnalyzed false contains no files,
# so each file is related by GENERATES. The package verification code (7.9)
# is defined over SHA-1 values and is left out.
# SPDX 2.3 requires a SHA-1 for every file (8.4), so each file is read from
# beside SHA256SUMS for it; the SHA-256 is the one SHA256SUMS already holds.
dir=$(dirname "$sums")
files="" n=0 sep=""
while read -r sha256 name; do
  n=$((n + 1))
  name=${name#\*}
  [[ -f "$dir/$name" ]] || die "$name is in SHA256SUMS but not beside it"
  sha1=$(sha1sum "$dir/$name" | cut -d' ' -f1)
  files+="$sep
    {\"fileName\": \"./$name\", \"SPDXID\": \"SPDXRef-File-$n\", \"checksums\": [{\"algorithm\": \"SHA1\", \"checksumValue\": \"$sha1\"}, {\"algorithm\": \"SHA256\", \"checksumValue\": \"$sha256\"}], \"licenseConcluded\": \"MIT\", \"copyrightText\": \"NOASSERTION\"}"
  sep=,
done < "$sums"
[[ $n -gt 0 ]] || die "SHA256SUMS at $sums lists no files"
rels=$(awk '{ printf ",\n    {\"spdxElementId\": \"SPDXRef-polinrider\", \"relationshipType\": \"GENERATES\", \"relatedSpdxElement\": \"SPDXRef-File-%d\"}", NR }' "$sums")

cat > "$out" <<JSON
{
  "spdxVersion": "SPDX-2.3",
  "dataLicense": "CC0-1.0",
  "SPDXID": "SPDXRef-DOCUMENT",
  "name": "polinrider-$tag",
  "documentNamespace": "$repo/releases/download/$tag/polinrider-$tag.spdx.json",
  "creationInfo": {
    "created": "$created",
    "creators": ["Person: Mandeep Singh", "Tool: packaging/sbom.sh"]
  },
  "packages": [
    {
      "name": "polinrider",
      "SPDXID": "SPDXRef-polinrider",
      "versionInfo": "$version",
      "supplier": "Person: Mandeep Singh",
      "downloadLocation": "git+$repo@$tag",
      "homepage": "https://polinriderscanner.com",
      "filesAnalyzed": false,
      "licenseConcluded": "MIT",
      "licenseDeclared": "MIT",
      "copyrightText": "Copyright (c) 2026 Mandeep Singh",
      "externalRefs": [
        {"referenceCategory": "PACKAGE-MANAGER", "referenceType": "purl", "referenceLocator": "pkg:github/meSingh/polinrider-scanner@$tag"}
      ]
    },
    {
      "name": "rust",
      "SPDXID": "SPDXRef-rust",
      "versionInfo": "$rust",
      "supplier": "Organization: The Rust Project",
      "downloadLocation": "https://static.rust-lang.org",
      "filesAnalyzed": false,
      "licenseConcluded": "NOASSERTION",
      "licenseDeclared": "MIT OR Apache-2.0",
      "copyrightText": "NOASSERTION"
    }
  ],
  "files": [$files
  ],
  "relationships": [
    {"spdxElementId": "SPDXRef-DOCUMENT", "relationshipType": "DESCRIBES", "relatedSpdxElement": "SPDXRef-polinrider"},
    {"spdxElementId": "SPDXRef-rust", "relationshipType": "BUILD_TOOL_OF", "relatedSpdxElement": "SPDXRef-polinrider"}$rels
  ]
}
JSON
