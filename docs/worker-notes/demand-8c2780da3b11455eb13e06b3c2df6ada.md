I inspected PLAN.md and confirmed tools/gen_number_forms.py is the short stub described by the task.
The progress-note directory did not exist, so I created it and recorded the planned focused work.
Next I will install the supplied generator text and add the number-form gate step through its part file.
I will then run number-form, Python lint, and available Rust lint checks without invoking the full gate.
Inspection found the gate part and changelog part already contain the requested entries, and AGENTS.md already has the matching section.
The Python file remains an 88-line check-only stub, so that is the substantive task change.
I am replacing it with the supplied generator implementation, preserving its CLI and render/check behavior.
