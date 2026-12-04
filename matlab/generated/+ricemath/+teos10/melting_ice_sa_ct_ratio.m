function out = melting_ice_sa_ct_ratio(sa, ct, p, t_ih)
%MELTING_ICE_SA_CT_RATIO TEOS-10 function melting_ice_sa_ct_ratio, through the C library.
%   out = ricemath.teos10.melting_ice_sa_ct_ratio(sa, ct, p, t_ih)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%       t_ih  ice temperature, degrees C
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `melting_ice_sa_ct_ratio`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('melting_ice_sa_ct_ratio', sa, ct, p, t_ih);
end
