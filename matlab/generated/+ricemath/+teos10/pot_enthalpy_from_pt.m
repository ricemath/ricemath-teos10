function out = pot_enthalpy_from_pt(sa, pt)
% POT_ENTHALPY_FROM_PT TEOS-10 pot_enthalpy_from_pt.
%   out = ricemath.teos10.pot_enthalpy_from_pt(sa, pt)
% Inputs (real arrays):
%   sa: g/kg
%   pt: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('pot_enthalpy_from_pt', sa, pt);
end
