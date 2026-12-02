package teos10

import "errors"

var (
	// ErrInvalidInput identifies an invalid argument.
	ErrInvalidInput = errors.New("invalid input")
	// ErrNoValue identifies a quantity without a finite value.
	ErrNoValue = errors.New("no value")
	// ErrNoConvergence identifies an iteration that did not converge.
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

// Error returns the Rust Display text.
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is matches the invalid-input sentinel.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes a quantity without a finite value.
type NoValueError struct{ Reason string }

// Error returns the Rust Display text.
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is matches the no-value sentinel.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes an iteration that did not converge.
type NoConvergenceError struct{ Reason string }

// Error returns the Rust Display text.
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is matches the no-convergence sentinel.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
