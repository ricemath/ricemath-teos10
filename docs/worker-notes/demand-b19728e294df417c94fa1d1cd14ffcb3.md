I will fix the listed Go shadowing and result-name findings and the Python line-length finding.
I will preserve arithmetic order and public signatures, then reduce only matching lint baselines.
I will run focused lint/tests and the declared project gate, recording any limits here.
Confirmed failing Ruff E501 before edits; replaced four shadowing declarations with assignments and wrapped the unchanged regex call.
Retained go/freezing.go:143 gocritic unnamedResult on MeltingIceIntoSeawater: naming its results changes a public signature, expressly excluded by this task. This exception must be included in the launcher commit message.
Both lint baselines already have no entries for the listed files; no counts can be reduced and neither baseline needs editing.
