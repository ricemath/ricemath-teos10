function out = sa_freezing_from_ct(ct, p)
%SA_FREEZING_FROM_CT TEOS-10 function sa_freezing_from_ct, through the C library.
%   out = ricemath.teos10.sa_freezing_from_ct(ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sa_freezing_from_ct`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sa_freezing_from_ct', ct, p);
end
