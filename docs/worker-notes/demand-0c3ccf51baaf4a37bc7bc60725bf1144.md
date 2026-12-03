Implement the Perl distribution scaffold and its strict lint configuration within the named paths.
Add the distribution tests first and verify their failure before implementing the module.
Extend the gate with the four Perl steps and add the authorized AGENTS quality rule.
Run focused Perl checks and the full project gate; record results and limitations here.
Read PLAN, AGENTS, provenance and the gate; local Perl tools are available with PERL5LIB. Added the distribution test first; corrected the Test2 load assertion and am checking its expected failure without the module.
The distribution test now passes all 10 assertions. Added all six dist files, the four gate steps and the exact AGENTS item; strict lint identified test style issues, which are being corrected without exceptions. Test2 loads at runtime so syntax checking also works when optional test dependencies are absent.
