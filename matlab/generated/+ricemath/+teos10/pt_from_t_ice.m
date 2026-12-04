function [out, err] = pt_from_t_ice(t, p, p_ref)
% PT_FROM_T_ICE TEOS-10 pt_from_t_ice.
%   out = ricemath.teos10.pt_from_t_ice(t, p, p_ref)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
%   p_ref: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('pt_from_t_ice', nargout, t, p, p_ref);
end
