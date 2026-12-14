# Compare stored matrices only on unique, paired scenarios. Keep changed
# normalized fixtures in the inventory but outside the matched cost cohort.
def checked($ok; $message): if $ok then . else error($message) end;
def paired:
  [.rows[] | select(.full_differential)]
  | checked(length == (unique_by(.scenario) | length); "duplicate scenario")
  | checked(all(.[]; .execution.statuses_match and
      .execution.original_ickb_status == .execution.cellscript_status and
      .cellscript_expected == .execution.cellscript_status); "inconsistent verdict");

def comparison($source; $now):
  ($source | paired) as $old
  | [$old[] as $prior
      | $now[$prior.scenario] as $new
      | $prior.execution as $a
      | $new.execution as $b
      | checked($new != null and $prior.result == $new.result and
          $prior.cellscript_expected == $new.cellscript_expected; $prior.scenario)
      | ($a.normalized_fixture_sha256 == $b.normalized_fixture_sha256) as $same
      | checked(($same | not) or (
          $a.original_ickb_binary_sha256 == $b.original_ickb_binary_sha256 and
          $a.original_ickb_exit_code == $b.original_ickb_exit_code and
          $a.tx_size_bytes == $b.tx_size_bytes and
          $a.failure_mode == $b.failure_mode); "reference drift in " + $prior.scenario)
      | {scenario:$prior.scenario, same_fixture:$same,
         accepted:($prior.cellscript_expected == "pass"),
         earlier_exit:$a.cellscript_exit_code, later_exit:$b.cellscript_exit_code}]
  | {total:length, same_fixture:map(select(.same_fixture)) | length,
     matched_accepts:map(select(.same_fixture and .accepted)) | length,
     excluded_accepts:map(select((.same_fixture | not) and .accepted) | .scenario) | sort,
     changed_exits:map(select(.earlier_exit != .later_exit) | del(.accepted)) | sort_by(.scenario),
     stored_status:$source.equivalence_status, stored_production_claim:$source.production_equivalence_claim};

def parse_groups:
  split("\n")[1:] | map(select(length>0) | split("\t")
    | checked(length==8; "group TSV width")
    | {snapshot:.[0], test:.[1], role:.[2], hash:.[3], bytes:(.[4]|tonumber),
       cycles:(.[5]|tonumber), stack:(.[6]|tonumber), touched:(.[7]|tonumber)})
  | checked(all(.[]; (.hash|test("^[a-f0-9]{64}$")) and .cycles>0 and .bytes>0 and .stack>0 and .touched>0); "bad group measurements")
  | checked(length == (unique_by(.snapshot,.test,.role)|length); "duplicate group");

def stats:
  {cases:unique_by(.test)|length, groups:length, cycles:map(.cycles)|add,
   unique_elf_bytes:unique_by(.hash)|map(.bytes)|add,
   peak_stack:map(.stack)|max, peak_touched:map(.touched)|max};

def costs($replay):
  . as $a
  | [.[] as $row | $replay[] | select(.test==$row.test and .role==$row.role)]
  | checked(length==($a|length); "missing public group")
  | {earlier:($a|stats),public:stats};

($latest[0] | paired | INDEX(.scenario)) as $now
| checked(($now|length)==187; "expected 187 reviewed cases")
| comparison($release[0]; $now) as $r
| comparison($closure[0]; $now) as $c
| comparison($default[0]; $now) as $d
| checked($r.excluded_accepts==[
    "differential: mint from receipt original vs CellScript agree",
    "differential: receipt group exact mint original vs CellScript agree"
  ]; "review changed normalized inputs before selecting costs")
| checked($c.excluded_accepts==[] and $c.matched_accepts==37; "closure cohort changed")
| ($history|parse_groups) as $archive
| ($public|parse_groups) as $replay
| checked(($replay|length)==38 and all($replay[]; .snapshot=="public"); "public group inventory")
| checked(($archive | map(select(.snapshot=="current") | [.test,.role]) | sort) ==
          ($replay | map([.test,.role]) | sort); "public groups differ from reviewed cases")
| ($archive|map(select(.snapshot=="old" and
      .test!="differential_mint_from_receipt_both_accept" and
      .test!="differential_receipt_group_exact_mint_both_accept"))) as $old
| checked(($old|unique_by(.test)|length)==$r.matched_accepts; "0.17 acceptance cohort")
| {matrices:{release_017:$r,closure:$c,archive_main:$d},
   measured_groups:{
     release_017_comparable_guards:($old | map(select(.test|test("dao_|owned_owner"))) | costs($replay)),
     release_017_matched_accepts:($old|costs($replay)),
     closure_accepts:($archive|map(select(.snapshot=="closure"))|costs($replay))},
   claim_scope:"Historical comparisons and measured group identity only",
   production_equivalence_claim:false}
