# Component guidelines

1. Keep each component focused. Split rendering, state or style when it has an independent responsibility.
2. Accept borrowed data and return native responses. Use builders for variants and closures for child content.
3. Resolve the active theme at render time. Use native editing, focus and input behavior when possible.
4. Document the API. Add a live example, usage notes and a copyable snippet driven by the inspector.
5. Test pointer and keyboard paths, semantic roles, disabled behavior and layout. Review [accessibility](accessibility.md) and [performance](performance.md) before release.
