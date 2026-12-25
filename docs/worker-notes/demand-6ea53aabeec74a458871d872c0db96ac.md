start: read AGENTS.md, find prior ada-2 branch work, add Ada uncertainty overloads for Conservative group.
merged prior ada-2 branch; missing: Pt_From_Entropy Ct_From_Entropy T_From_Ct Ct/Pt_First_Derivatives(+Wrt_T) Ct_From_Enthalpy Ct_Maxdensity Sa_From_Rho
next: write Ct_Props Sa_From_Rho/Ct_Maxdensity overloads via Rho/Alpha Measured grads
committed ct_props overloads (unbuilt)
wrote Conservative root overloads, building
lib builds; next tests in ada/tests/uncertain_tests.adb
tests written, building aunit
- 2026-12-25T11:17:22Z launcher: no commit for 60 s; 307 s elapsed. Files changed so far: ada/src/ricemath_teos10-numerics-conservative.adb, ada/src/ricemath_teos10-numerics-conservative.ads, ada/src/ricemath_teos10-numerics-ct_props.adb, ada/src/ricemath_teos10-numerics-ct_props.ads, ada/src/ricemath_teos10-numerics-ct_uncertain.adb, ada/src/ricemath_teos10-numerics-ct_uncertain.ads, ada/src/ricemath_teos10-numerics-density.adb, ada/src/ricemath_teos10-numerics-density.ads, ada/src/ricemath_teos10-numerics-freezing.adb, ada/src/ricemath_teos10-numerics-freezing.ads, ada/src/ricemath_teos10-numerics-geostrophy.adb, ada/src/ricemath_teos10-numerics-geostrophy.ads.
- 2026-12-25T11:18:23Z launcher: no commit for 60 s; 367 s elapsed. Files changed so far: ada/src/ricemath_teos10-numerics-conservative.adb, ada/src/ricemath_teos10-numerics-conservative.ads, ada/src/ricemath_teos10-numerics-ct_props.adb, ada/src/ricemath_teos10-numerics-ct_props.ads, ada/src/ricemath_teos10-numerics-ct_uncertain.adb, ada/src/ricemath_teos10-numerics-ct_uncertain.ads, ada/src/ricemath_teos10-numerics-density.adb, ada/src/ricemath_teos10-numerics-density.ads, ada/src/ricemath_teos10-numerics-freezing.adb, ada/src/ricemath_teos10-numerics-freezing.ads, ada/src/ricemath_teos10-numerics-geostrophy.adb, ada/src/ricemath_teos10-numerics-geostrophy.ads.
scalar overloads + tests pass (11 aunit ok); now derivative-function overloads (Pair/Triple_Measured arrays)
