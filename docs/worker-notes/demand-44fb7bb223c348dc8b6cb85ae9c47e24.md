I will inspect the XLL API and coverage tests for the eight named C functions.
I will add existing-name mappings or technical exclusions where the cell interface cannot expose an API.
I will implement any remaining wrappers with focused tests, regenerate the XLL gap list, and run relevant gate steps.
The full gate is reserved for factory validation under the session instructions.

Inspected XLL entry points and coverage: five scalar/text metadata APIs are representable; three bulk mutation APIs require native records and pointers. Next: tests first, then wrappers and explicit coverage reasons.
