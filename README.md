# daygic-plugins

A monorepo managed by [smith](https://github.com/monosmith-app/monosmith).

## Everyday commands

```sh
smith add app web --lang node        # an app: something you run or deploy
smith add lib core --lang go         # a library: code the other projects import
smith add package sdk --lang python  # a package: published on release

smith build | test | lint            # every project, in dependency order, cached
smith test --affected                # only what changed since main
smith graph                          # how projects depend on each other
smith release --dry-run              # what the next release would publish
smith doctor                         # check the workspace is healthy
```

Commits follow [Conventional Commits](https://www.conventionalcommits.org): `feat:` releases a
minor version, `fix:` a patch, and a breaking change a major one.
