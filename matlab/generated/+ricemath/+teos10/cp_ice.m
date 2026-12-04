function out = cp_ice(t, p)
% CP_ICE TEOS-10 cp_ice.
%   out = ricemath.teos10.cp_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('cp_ice', t, p);
end
