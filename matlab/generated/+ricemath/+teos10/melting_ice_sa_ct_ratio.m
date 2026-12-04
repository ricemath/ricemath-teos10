function [out, err] = melting_ice_sa_ct_ratio(sa, ct, p, t_ih)
% MELTING_ICE_SA_CT_RATIO TEOS-10 melting_ice_sa_ct_ratio.
%   out = ricemath.teos10.melting_ice_sa_ct_ratio(sa, ct, p, t_ih)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
%   t_ih: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('melting_ice_sa_ct_ratio', nargout, sa, ct, p, t_ih);
end
