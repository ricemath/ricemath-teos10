function out = ct_from_entropy(sa, entropy)
%CT_FROM_ENTROPY TEOS-10 function ct_from_entropy, through the C library.
%   out = ricemath.teos10.ct_from_entropy(sa, entropy)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       entropy  specific entropy, J/(kg K)
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `ct_from_entropy`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('ct_from_entropy', sa, entropy);
end
