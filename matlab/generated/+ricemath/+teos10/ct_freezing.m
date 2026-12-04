function out = ct_freezing(sa, p)
% CT_FREEZING TEOS-10 ct_freezing.
%   out = ricemath.teos10.ct_freezing(sa, p)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('ct_freezing', sa, p);
end
