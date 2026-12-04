function out = pt_from_ct(sa, ct)
%PT_FROM_CT TEOS-10 function pt_from_ct, through the C library.
%   out = ricemath.teos10.pt_from_ct(sa, ct)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `pt_from_ct`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('pt_from_ct', sa, ct);
end
