# Compare each failing assertion with its actual binary, role and exit.
def counts:
  {passed: map(select(.status=="ok"))|length,
   failed: map(select(.status=="FAILED"))|length,
   ignored: map(select(.status=="ignored"))|length};
def difference($case):
  if $case.name=="tests::release_binary_hashes_match_deployment_references" then
    if ($case.body | contains("left: Byte32(0x\($code))")) and
       ($case.body | contains("right: Byte32(0x\($original))")) and $code != $original
    then {test:$case.name, reason:"deployment-data-hash"}
    else error("Unexpected deployment identity") end
  else
    ($case.body | capture("source: (?<group>Inputs\\[0\\]\\.(Lock|Type)), cause: ValidationFailure: see error code (?<actual>-?[0-9]+) on page [^ ]*/by-data-hash/(?<hash>[0-9a-f]+)\\.html#(?<link>-?[0-9]+) \\}\\), expected_error_code: (?<expected>-?[0-9]+)")) as $e
    | if $e.hash==$code and $e.actual==$e.link and $e.actual!="0" and $e.expected!="0"
      then {test:$case.name, reason:"exit",group:$e.group,actual:($e.actual|tonumber),expected:($e.expected|tonumber)}
      else error("Unexpected script identity or exit") end
  end;
[split("\n")[] | select(startswith("test tests::")) |
 capture("^test (?<name>tests::[^ ]+)( - should panic)? \\.\\.\\. (?<status>ok|FAILED|ignored)")] as $tests
| [split("\n---- ")[] | capture("^(?<name>tests::[^ ]+) stdout ----\n(?<body>.*)$";"m")
   | difference(.)] as $differences
| if ($tests|length)!=268 or ($tests|map(.name)|unique|length)!=268 or
     ($tests|map(select(.status=="FAILED")|.name)|sort) != ($differences|map(.test)|sort)
  then error("Missing or unexpected tests") else
    {process_exit:$exit, test_lines_sha256:$digest, full:($tests|counts),
     ickb_logic:($tests|map(select(.name|startswith("tests::ickb_logic::")))|counts),
     differences:$differences}
  end
