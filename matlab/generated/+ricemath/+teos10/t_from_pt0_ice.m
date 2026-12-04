function [out, err] = t_from_pt0_ice(pt0, p)
% T_FROM_PT0_ICE TEOS-10 t_from_pt0_ice.
%   out = ricemath.teos10.t_from_pt0_ice(pt0, p)
% Inputs (real arrays):
%   pt0: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('t_from_pt0_ice', nargout, pt0, p);
end
