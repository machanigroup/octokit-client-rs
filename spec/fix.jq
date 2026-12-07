# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0

# Cuts and fixes GitHub's REST API description so progenitor can take it.
# `just regenerate` runs this over the pinned download, then
# `cargo xtask generate` splits the result into one spec per API tag, drops
# what progenitor still refuses, and writes spec/dropped.md.
#
# Everything this script removes or changes is recorded under the top-level
# keys x-octokit-dropped and x-octokit-narrowed, so the report lists it.

def methods: ["get", "put", "post", "delete", "patch", "head", "options", "trace"];

# Resolves a local $ref (only #/components/... ones occur).
def resolve($root):
  if type == "object" and has("$ref")
  then .["$ref"] | ltrimstr("#/") | split("/") as $p | $root | getpath($p)
  else . end;

def success_codes: (.responses // {}) | keys | map(select(test("^2[0-9][0-9]$"))) | sort;

# Of several 2xx responses, the one to keep: 200 if there is one, else the
# first with a body, else the lowest code.
def chosen($root):
  success_codes as $ok
  | if ($ok | index("200")) then "200"
    else ([ $ok[] as $c | select((.responses[$c] | resolve($root) | .content // {}) | length > 0) | $c ] + $ok)[0]
    end;

# An operation that only answers with a redirect (archive and log downloads):
# reqwest follows the redirect, so the client sees the final 200 and its bytes.
def redirect_only: success_codes == [] and ((.responses // {}) | has("302"));

def binary_200: {"200": {"description": "The downloaded file, after following the redirect.", "content": {"application/octet-stream": {"schema": {"type": "string", "format": "binary"}}}}};

. as $root
# Operations that cannot be generated, decided before progenitor sees them.
| .["x-octokit-dropped"] = [
    .paths | to_entries[] | .key as $path | .value | to_entries[]
    | select(.key as $m | methods | index($m))
    | .key as $method | .value
    | select(success_codes == [] and (redirect_only | not))
    | {operationId, method: $method, path: $path, tag: (.tags[0] // "untagged"),
       reason: "The description lists no success (2xx) response, only \((.responses // {}) | keys | join(", ")); there is nothing to type."}
  ]
| .["x-octokit-narrowed"] = [
    .paths | to_entries[] | .key as $path | .value | to_entries[]
    | select(.key as $m | methods | index($m))
    | .key as $method | .value
    | select((success_codes | length) > 1)
    | {operationId, method: $method, path: $path, tag: (.tags[0] // "untagged"),
       kept: chosen($root), other: (success_codes - [chosen($root)])}
  ]
| ([.["x-octokit-dropped"][].operationId]) as $drop
| .paths |= with_entries(
    .value |= with_entries(
      if (.key as $m | methods | index($m)) then
        if (.value.operationId as $id | $drop | index($id)) then empty
        elif (.value | redirect_only) then .value.responses = binary_200
        else .value |= (chosen($root) as $c | .responses = {($c): .responses[$c]})
        end
      else . end)
    | select(.value | to_entries | map(select(.key as $m | methods | index($m))) | length > 0))
# Schema titles become Rust type names, and GitHub reuses them: the
# nullable-simple-user and simple-user components are both titled "Simple
# User", and inline copies of a schema keep its title. typify refuses two types
# with one name, so titles go and types are named after component keys and
# their place in the document. (A property called "title" is an object, not a
# string, so it stays.)
| .info as $info
| walk(if type == "object" and (.title | type) == "string" then del(.title) else . end)
| .info = $info
# An enum whose values differ only in "+1" and "-1" (reaction sort keys) gives
# typify two identical variant names; such enums are read as plain strings.
| walk(if type == "object" and (.enum | type) == "array"
          and ([.enum[] | select(type == "string" and test("[+-]1$"))] | length) > 1
       then del(.enum) else . end)
# progenitor takes one media type per request body and per response: keep
# JSON when it is offered, otherwise the first one listed.
| def one_media: if (.content | type) == "object" and (.content | length) > 1
    then .content |= (if has("application/json") then {"application/json": .["application/json"]} else (to_entries[0] | {(.key): .value}) end)
    else . end;
  .paths[][] |= (if type == "object" and has("responses") then
      (.requestBody |= (if . then one_media else . end)) | .responses[] |= one_media
    else . end)
# A request body whose media types carry no schema (repos/get-content has one
# holding only response examples, on a GET) describes nothing: it goes.
| .paths[][] |= (if type == "object" and (.requestBody.content | type) == "object"
      and ([.requestBody.content[] | select(has("schema"))] | length) == 0
    then del(.requestBody) else . end)
# openapiv3 refuses "example": null, and an example that is a $ref points at
# the examples removed above.
| walk(if type == "object" and has("example")
          and (.example == null or ((.example | type) == "object" and (.example | has("$ref"))))
       then del(.example) else . end)
# GitHub's own response examples, and its responses, leave out some fields
# the description lists as required but nullable. A missing required field
# fails the whole response, so a required field that may be null is read as
# optional: absent and null both become None.
| .components.schemas as $schemas
| def nullable_prop: (.nullable == true)
    or ((."$ref" // "") | startswith("#/components/schemas/")
        and ($schemas[ltrimstr("#/components/schemas/")].nullable == true));
  walk(if type == "object" and (.required | type) == "array" and (.properties | type) == "object"
       then .properties as $p | .required |= map(select(($p[.] // {}) | nullable_prop | not))
       else . end)
# Error responses are not typed: progenitor hands them back as
# Error::UnexpectedResponse with the raw response, the same for every call.
# Examples are documentation only and are most of the file's size.
| del(.components.examples)
| del(.. | objects | select(has("schema") and has("examples")) | .examples)
| del(.paths[][] | objects | .["x-github"])
