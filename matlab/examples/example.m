% TEOS-10 calls in double precision and the optional error form.
% Copyright (c) 2026 Kevin J. Rice
sa = ricemath.teos10.sa_from_sp(35, 0);
fprintf('sa_from_sp: %.12g\n', sa);
fprintf('rho_t: %.12g\n', ricemath.teos10.rho_t(sa, 10, 1000));
fprintf('ct_from_t: %.12g\n', ricemath.teos10.ct_from_t(sa, 10, 1000));
fprintf('t_freezing: %.12g\n', ricemath.teos10.t_freezing(sa, 1000));
fprintf('rho_ice: %.12g\n', ricemath.teos10.rho_ice(-10, 0));
[result, err] = ricemath.teos10.rho_t(-1, 10, 1000);
fprintf('error: status=%.12g kind=%s field=%s\n', err.status, err.kind_name, err.field);
