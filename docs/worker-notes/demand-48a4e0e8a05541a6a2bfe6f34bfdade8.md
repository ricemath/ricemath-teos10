Plan: fix Go errcheck/gocritic/govet sites, ruff in py files, tsc in teos10.js; lower baselines. Start 21:46:56
Go non-test sites fixed; next errcheck tests
errcheck tests fixed via mustAny; checking govet in last_test/uncertain_test, then python/js
python fixed, generators output unchanged; tsc next
final: all sites fixed; go vet/golangci/test green, ruff/tsc/check_lints green
