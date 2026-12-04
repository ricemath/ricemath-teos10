function test_errors()
    % TEST_ERRORS Public error forms retain Rust Display text and C detail fields.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid salinity, when two outputs are requested, details replace a throw.
%! [result, err] = ricemath.teos10.rho_t(-1, 10, 0);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'sa');
%! assert(err.reason, 'must be finite and at least 0');
%! assert(err.message, 'invalid input sa: must be finite and at least 0');

%!test
%! % Given invalid salinity, when one output is requested, Rust Display text is used.
%! caught = false;
%! try
%!   result = ricemath.teos10.rho_t(-1, 10, 0);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:teos10:invalid_input');
%!   assert(err.message, 'invalid input sa: must be finite and at least 0');
%! end
%! assert(caught);

%!test
%! % Given valid input, when two outputs are requested, the error is empty.
%! [result, err] = ricemath.teos10.rho_t(35, 10, 0);
%! assert(isscalar(result) && isfinite(result));
%! assert(isempty(err));
