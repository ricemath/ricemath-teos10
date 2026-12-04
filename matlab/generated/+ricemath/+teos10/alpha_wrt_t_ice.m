function [out, err] = alpha_wrt_t_ice(t, p)
% ALPHA_WRT_T_ICE TEOS-10 alpha_wrt_t_ice.
%   out = ricemath.teos10.alpha_wrt_t_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('alpha_wrt_t_ice', nargout, t, p);
end
