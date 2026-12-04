function out = stability_ratio(sa1, ct1, p1, sa2, ct2, p2)
%STABILITY_RATIO TEOS-10 function stability_ratio, through the C library.
%   out = ricemath.teos10.stability_ratio(sa1, ct1, p1, sa2, ct2, p2)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa1  real array
%       ct1  real array
%       p1  real array
%       sa2  real array
%       ct2  real array
%       p2  real array
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `stability_ratio`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('stability_ratio', sa1, ct1, p1, sa2, ct2, p2);
end
