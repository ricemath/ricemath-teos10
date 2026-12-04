function [out1, out2] = pt_first_derivatives(sa, ct)
%PT_FIRST_DERIVATIVES TEOS-10 function pt_first_derivatives, through the C library.
%   [out1, out2] = ricemath.teos10.pt_first_derivatives(sa, ct)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%
%   Outputs: 2 result array(s) with the input shape, in the units of the
%   Rust documentation of `pt_first_derivatives`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out1, out2] = ricemath_teos10_call('pt_first_derivatives', sa, ct);
end
