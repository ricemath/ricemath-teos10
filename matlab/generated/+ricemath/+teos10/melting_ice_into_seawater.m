function [out1, out2] = melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)
%MELTING_ICE_INTO_SEAWATER TEOS-10 function melting_ice_into_seawater, through the C library.
%   [out1, out2] = ricemath.teos10.melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%       w_ih  real array
%       t_ih  real array
%
%   Outputs: 2 result array(s) with the input shape, in the units of the
%   Rust documentation of `melting_ice_into_seawater`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out1, out2] = ricemath_teos10_call('melting_ice_into_seawater', sa, ct, p, w_ih, t_ih);
end
