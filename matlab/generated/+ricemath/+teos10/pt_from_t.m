function [out, err] = pt_from_t(sa, t, p, p_ref)
% PT_FROM_T TEOS-10 pt_from_t.
%   out = ricemath.teos10.pt_from_t(sa, t, p, p_ref)
% Inputs (real arrays):
%   sa: g/kg
%   t: degrees C
%   p: dbar
%   p_ref: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('pt_from_t', nargout, sa, t, p, p_ref);
end
