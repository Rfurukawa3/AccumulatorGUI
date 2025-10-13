<!--
  SYNC IMPACT REPORT
  ==================
  Version Change: 0.0.0 → 1.0.0

  Change Summary:
  - Initial constitution ratification
  - Added 7 core principles focused on SOLID, Rust best practices, maintainability
  - Added Development Standards section
  - Added Quality Assurance section
  - Established governance framework

  Modified Principles:
  - I. Single Responsibility (NEW)
  - II. Interface Segregation & Dependency Inversion (NEW)
  - III. Open/Closed Principle (NEW)
  - IV. Liskov Substitution & Polymorphism (NEW)
  - V. Rust Idioms & Safety (NEW)
  - VI. Modular Architecture (NEW)
  - VII. Test-Driven Development (NEW)

  Added Sections:
  - Development Standards (code style, documentation, error handling)
  - Quality Assurance (testing, code review, performance)

  Templates Requiring Updates:
  ✅ plan-template.md - Updated Constitution Check with principle checklist
  ✅ plan-template.md - Added Rust-specific Technical Context defaults
  ✅ plan-template.md - Updated Complexity Tracking with principle violations
  ✅ plan-template.md - Updated Project Structure with Rust conventions
  ✅ spec-template.md - Added Non-Functional Requirements (Rust-specific)
  ✅ tasks-template.md - Updated Path Conventions with Rust specifics
  ✅ tasks-template.md - Updated Setup phase with cargo commands
  ✅ tasks-template.md - Updated Foundational phase with Rust infrastructure
  ✅ tasks-template.md - Updated User Story implementation with Rust patterns
  ✅ tasks-template.md - Updated Polish phase with cargo quality tools

  Follow-up TODOs:
  - None - all placeholders resolved
-->

# AccumulatorGUI Constitution

## Core Principles

### I. Single Responsibility Principle

Each module, struct, trait, and function MUST have a single, well-defined purpose. Components that handle multiple concerns MUST be refactored into focused, cohesive units.

**Rules:**
- One struct/module handles one domain concept or responsibility
- Functions should do one thing and do it well
- Avoid "god objects" or modules that accumulate unrelated functionality
- If a module name contains "and" or "manager", reconsider its design

**Rationale:** Single responsibility increases testability, reduces coupling, and makes code easier to understand and maintain. Changes to one concern should not require modifications across multiple responsibilities.

### II. Interface Segregation & Dependency Inversion

Depend on abstractions (traits), not concrete implementations. Clients MUST NOT be forced to depend on methods they do not use.

**Rules:**
- Define narrow, focused traits for specific capabilities
- Use trait bounds to specify required behavior
- Prefer dependency injection via trait parameters over hard-coded dependencies
- Split large traits into smaller, cohesive ones when clients need different subsets
- High-level modules should not depend on low-level modules; both depend on abstractions

**Rationale:** Trait-based design enables modularity, testability (via mocks), and flexibility. Interface segregation prevents bloated interfaces and unnecessary coupling.

### III. Open/Closed Principle

Software entities MUST be open for extension but closed for modification. Extend behavior through composition, traits, and generic programming rather than modifying existing code.

**Rules:**
- Use trait implementations to add new behavior to existing types
- Leverage Rust's enum pattern matching for extensible state machines
- Design modules with extension points (traits, generics) from the start
- Avoid modifying stable, tested code when adding features—extend instead
- Use builder patterns and configuration for customization

**Rationale:** Extending without modification reduces regression risk, preserves backward compatibility, and allows safe evolution of the codebase.

### IV. Liskov Substitution & Polymorphism

Trait implementations MUST honor the contracts and invariants defined by the trait. Subtypes (implementors) must be substitutable for their base trait without breaking correctness.

**Rules:**
- Trait implementations must not weaken preconditions or strengthen postconditions
- Document trait contracts and invariants clearly
- Ensure all implementations respect expected behavior
- Use Rust's type system to enforce contracts at compile time
- Prefer sealed traits (pub trait in private module) when exhaustive control is needed

**Rationale:** Substitutability ensures that generic code can rely on trait contracts, enabling robust polymorphic behavior without runtime surprises.

### V. Rust Idioms & Safety

Write idiomatic Rust that leverages ownership, borrowing, and the type system to guarantee memory safety and prevent data races.

**Rules:**
- Embrace Rust's ownership model: no unnecessary cloning, prefer borrowing
- Use `Result<T, E>` for recoverable errors, `panic!` only for unrecoverable bugs
- Avoid `unsafe` unless absolutely necessary; document and encapsulate any unsafe code
- Use zero-cost abstractions: iterators, closures, generics
- Follow Rust naming conventions: snake_case for functions/variables, CamelCase for types
- Leverage Rust's type system: newtype pattern, enums for state, Option for nullability
- Use `cargo clippy` to enforce idiomatic patterns
- Prefer immutability by default; use `mut` only when necessary

**Rationale:** Idiomatic Rust code is safer, more efficient, and easier for Rust developers to understand. The compiler and type system are powerful tools for preventing bugs at compile time.

### VI. Modular Architecture

System MUST be organized into independent, loosely-coupled modules with clear boundaries and minimal dependencies.

**Rules:**
- Structure code into logical modules/crates: core domain, adapters, UI, utilities
- Each module has a clear API surface (public interface)
- Minimize cross-module dependencies; use dependency injection for inter-module communication
- Prefer crate-level separation for large features
- Use Cargo workspaces for multi-crate projects
- Avoid circular dependencies between modules
- Document module responsibilities and dependencies in module-level comments

**Rationale:** Modular architecture improves scalability, parallel development, testability, and reusability. Clear boundaries reduce cognitive load and enable safe refactoring.

### VII. Test-Driven Development (Recommended)

Tests SHOULD be written before or alongside implementation to validate behavior and enable confident refactoring.

**Rules:**
- Write unit tests for all public functions and critical logic
- Use integration tests to validate module interactions and public APIs
- Tests must be deterministic, isolated, and fast
- Use property-based testing (e.g., `proptest`) for complex invariants
- Aim for high code coverage but prioritize meaningful tests over metrics
- Tests should document expected behavior and edge cases
- Refactor tests as ruthlessly as production code

**Rationale:** TDD ensures correctness, provides regression protection, and serves as living documentation. Tests enable safe refactoring and rapid iteration.

## Development Standards

### Code Style & Formatting

- Use `rustfmt` for consistent formatting across the project
- Use `cargo clippy` to catch common mistakes and enforce idioms
- Follow Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- Maximum line length: 100 characters (rustfmt default)
- Document all public APIs with doc comments (`///`)

### Documentation

- Every public module, struct, trait, and function MUST have documentation
- Use examples in doc comments where appropriate
- Maintain a top-level README.md with project overview and quickstart
- Document architectural decisions in `docs/adr/` (Architecture Decision Records)
- Keep documentation synchronized with code changes

### Error Handling

- Use custom error types (enum) for domain-specific errors
- Implement `std::error::Error` and `Display` for custom errors
- Consider using `thiserror` or `anyhow` for ergonomic error handling
- Provide context when propagating errors (use `.context()` or `.map_err()`)
- Log errors at appropriate levels; surface user-friendly messages in UI

### Dependency Management

- Keep dependencies minimal and justified
- Prefer well-maintained crates with active communities
- Pin dependencies in `Cargo.lock` for reproducible builds
- Document why each major dependency is needed
- Regularly audit dependencies with `cargo audit`

## Quality Assurance

### Testing Requirements

- All new features MUST include tests
- Bug fixes MUST include regression tests
- Integration tests MUST cover critical user journeys
- Performance-sensitive code SHOULD include benchmarks (using `criterion`)
- Run tests locally before submitting changes: `cargo test --all`

### Code Review

- All changes MUST be reviewed by at least one other developer
- Reviewers MUST verify compliance with this constitution
- Check for: correctness, readability, test coverage, documentation
- Request architectural review for changes affecting multiple modules

### Performance & Optimization

- Profile before optimizing; avoid premature optimization
- Use `cargo bench` for performance-critical paths
- Document performance requirements and constraints in plan.md
- Prefer clarity over cleverness unless performance requires optimization
- Use zero-cost abstractions; avoid runtime overhead when compile-time solutions exist

## Governance

### Authority

This constitution is the authoritative source for all architectural and development decisions. When in doubt, refer to these principles.

### Amendments

Amendments to this constitution require:
1. Written proposal with rationale
2. Review by project maintainers
3. Update of version number according to semantic versioning
4. Propagation of changes to all dependent templates
5. Documentation in the Sync Impact Report

### Compliance

- All pull requests MUST verify compliance with these principles
- Constitution violations MUST be justified in the Complexity Tracking section of plan.md
- Simpler alternatives MUST be documented when complexity is unavoidable
- Regular reviews (quarterly) to ensure adherence and relevance

### Version Control

Version bumps follow semantic versioning:
- **MAJOR**: Backward-incompatible governance changes or principle removals
- **MINOR**: New principles or material expansions to existing guidance
- **PATCH**: Clarifications, wording improvements, non-semantic refinements

**Version**: 1.0.0 | **Ratified**: 2025-10-13 | **Last Amended**: 2025-10-13
