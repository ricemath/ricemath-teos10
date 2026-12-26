function [sa, ct, err] = melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)
% MELTING_ICE_INTO_SEAWATER TEOS-10 melting_ice_into_seawater.
%   [sa, ct] = ricemath.teos10.melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
%   w_ih: unitless
%   t_ih: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [sa, ct, err] = ricemath_teos10_call('melting_ice_into_seawater', nargout, sa, ct, p, w_ih, t_ih);
end
