function [sa, ct, w_ih, err] = frazil_properties(sa_bulk, h_bulk, p)
% FRAZIL_PROPERTIES TEOS-10 frazil_properties.
%   [sa, ct, w_ih] = ricemath.teos10.frazil_properties(sa_bulk, h_bulk, p)
% Inputs (real arrays):
%   sa_bulk: g/kg
%   h_bulk: J/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [sa, ct, w_ih, err] = ricemath_teos10_call('frazil_properties', nargout, sa_bulk, h_bulk, p);
end
