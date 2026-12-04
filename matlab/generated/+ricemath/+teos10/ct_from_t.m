function out = ct_from_t(sa, t, p)
% CT_FROM_T TEOS-10 ct_from_t.
%   out = ricemath.teos10.ct_from_t(sa, t, p)
% Inputs (real arrays):
%   sa: g/kg
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('ct_from_t', sa, t, p);
end
