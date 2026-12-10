# MODULES AND PACKAGES

## Modules

Modules organize code into separate, reusable and independent units. They provide namespaces and control the visibility of declarations.

Each source file defines a module through a declaration at the beginning of the file.

```sena
module users

public function get_user(id: uuid): User? {
    // Implementation
}
```

The `module` declaration identifies the module associated with the file. It does not require a block enclosing the entire file.

Each module must have a unique module path within its package.

### Module Organization

The directory structure determines the hierarchical organization of modules.

For example:

```text
src/
├── main.sena
├── users.sena
├── database.sena
└── authentication/
    ├── login.sena
    └── permissions.sena
```

The corresponding module declarations are:

```sena
// users.sena
module users

// database.sena
module database

// authentication/login.sena
module authentication.login

// authentication/permissions.sena
module authentication.permissions
```

This approach eliminates the need for additional module declaration files, such as `mod.sena`.

### Importing Modules

The `import` keyword makes a module available in the current file.

```sena
import users
import database

let user = users.get_user(user_id)
database.connect()
```

Imported modules are accessed through their module names. This avoids unnecessary naming conflicts and makes the origin of declarations explicit.

### Module Aliases

The `as` keyword allows modules to be imported under a different name.

```sena
import database as db

db.connect()
```

Aliases are particularly useful when module names are long or when multiple modules have similar names.

### Importing Specific Declarations

Individual declarations can also be imported directly from a module.

```sena
import users.get_user

let user = get_user(user_id)
```

Declarations can also be renamed during import.

```sena
import users.get_user as find_user

let user = find_user(user_id)
```

### Nested Modules

Modules can be organized hierarchically using their directory structure.

For example:

```sena
module authentication.login

public function authenticate() {
    // Implementation
}
```

A nested module can be imported using its complete path.

```sena
import authentication.login

authentication.login.authenticate()
```

Importing a parent module does not automatically import all its nested modules or expose their declarations.

### Visibility

Declarations are private by default. The `public` keyword makes a declaration accessible outside its defining module.

```sena
module users

struct User {
    id: uuid,
    name: string
}

public function get_user(id: uuid): User? {
    // Implementation
}
```

In this example, `get_user` is accessible from other modules, while `User` remains private.

Visibility rules apply to functions, structures, enums, constants and other declarations.

## Packages

A package is an independent distribution and dependency management unit. It groups related modules and defines the metadata required to build, distribute and reuse software.

Unlike modules, which organize code within a package, packages define the boundaries of independent projects and reusable libraries.

### Package Structure

Every SENA project contains a manifest file named `sena.pkg`.

The manifest defines package information, dependencies, build configuration and other project settings.

A typical project structure is:

```text
my_project/
├── sena.pkg
├── sena.lock
└── src/
    ├── main.sena
    ├── users.sena
    └── database.sena
```

### Package Manifest

The `sena.pkg` file uses a declarative configuration syntax designed for the SENA ecosystem.

```sena
package {
    name = "my_project"
    version = "1.0.0"
    description = "An example SENA application"
    license = "MIT"
}

dependencies {
    http = "^1.2"
    database = "^2.0"
}

dev_dependencies {
    test_utils = "^1.0"
}
```

The `package` section defines the package metadata.

The `dependencies` section declares packages required by the application, while `dev_dependencies` contains packages required only during development, testing or other development-related tasks.

The manifest is declarative and does not execute arbitrary SENA code.

### Package Imports

External packages can be imported using the same `import` syntax used for internal modules.

```sena
import http

let response = await http.get("https://example.com")
```

The package manager resolves the imported package using the project's manifest and dependency configuration.

Once a package is available, its public modules and declarations can be imported using their respective module paths.

### Dependencies

Packages can depend on other packages to reuse existing functionality.

Dependencies are declared in the `sena.pkg` manifest.

The SENA package manager supports multiple dependency sources.

**Registry dependencies:**

```sena
dependencies {
    http = "^1.2"
}
```

Registry dependencies are downloaded from the official SENA Registry by default.

**Local dependencies:**

```sena
dependencies {
    shared = { path = "../shared" }
}
```

Local dependencies reference packages located in the local filesystem.

**Git dependencies:**

```sena
dependencies {
    utilities = {
        git = "https://github.com/example/utilities",
        tag = "v1.0.0"
    }
}
```

Git dependencies allow projects to use packages hosted in external repositories. The resolved commit is recorded in the lockfile to ensure reproducible installations.

### Version Requirements

The package manager uses semantic versioning to manage dependency compatibility.

Version requirements determine which package versions are eligible for installation.

For example:

```sena
dependencies {
    http = "^1.2"
    database = "~2.1"
}
```

The `^` operator allows compatible updates that do not change the major version, while `~` allows compatible updates within the specified minor version.

Exact versions can also be specified when necessary.

```sena
dependencies {
    http = "1.2.5"
}
```

The package manager resolves compatible versions while considering the requirements of all dependencies.

### Lockfile

The `sena.lock` file records the exact dependency versions resolved for a project.

Unlike the manifest, which specifies acceptable version requirements, the lockfile records the concrete versions selected by the package manager.

For example:

```sena
lock {
    version = 1
    package = "my_project"
}

dependencies {
    http {
        version = "1.2.5"
        source = registry
        checksum = "sha256:..."
    }

    database {
        version = "2.1.0"
        source = registry
        checksum = "sha256:..."
    }

    json {
        version = "3.0.1"
        source = registry
        checksum = "sha256:..."
    }
}
```

The example includes both direct and indirect dependencies. Indirect dependencies are packages required by other dependencies.

The lockfile is generated and maintained automatically by the package manager. Developers should not need to edit it manually.

It provides:

- Exact dependency versions.
- Dependency source information.
- Package integrity verification.
- Complete dependency resolution.
- Reproducible installations.

The lockfile must be committed to version control so that other developers and build environments can use the same dependency versions.

### Package Manager

SENA provides an integrated package manager responsible for managing dependencies and package distribution.

The package manager provides the following commands:

| Command | Description |
|---|---|
| `sena new` | Creates a new project. |
| `sena init` | Initializes an existing project. |
| `sena add` | Adds a dependency. |
| `sena remove` | Removes a dependency. |
| `sena install` | Installs project dependencies. |
| `sena update` | Updates dependencies within their declared version requirements. |
| `sena outdated` | Lists outdated dependencies. |
| `sena tree` | Displays the dependency tree. |
| `sena audit` | Checks dependencies for known vulnerabilities. |
| `sena search` | Searches for available packages. |
| `sena info` | Displays package information. |
| `sena publish` | Publishes a package to a registry. |
| `sena clean` | Removes generated files and temporary cache data. |

The package manager also supports offline installations when the required packages are already available locally.

A frozen installation can be requested to ensure that the lockfile is not modified:

```bash
sena install --frozen
```

If the manifest and lockfile are incompatible, the command reports an error instead of silently changing the resolved dependencies.

### Package Registry

The SENA ecosystem provides an official package registry for discovering, publishing and distributing packages.

The registry stores package metadata, available versions, documentation, licenses, dependencies and integrity information.

Developers can search for packages using:

```bash
sena search http
```

The registry should also provide a web interface where developers can explore packages, read documentation, review compatibility information and inspect available versions.

### Package Storage and Caching

The package manager maintains a shared local package cache to avoid repeatedly downloading the same dependencies across different projects.

Packages are stored using a content-addressable storage system, allowing identical package contents to share the same cached data.

Every downloaded package must have its integrity verified against its recorded checksum.

This approach reduces disk usage, network traffic and installation time.

### Dependency Security

The package manager must verify package integrity and provide information about package origins.

The registry should support package ownership information, version history and publication verification.

The `sena audit` command checks dependencies against known vulnerability databases and reports potentially unsafe packages.

Future versions may introduce a permission system for controlling package access to sensitive resources, such as the filesystem, network and external processes.

### Workspaces

Workspaces allow multiple related packages to be managed within a single repository.

They are particularly useful for applications containing separate frontend, backend and shared packages.

For example:

```text
my_project/
├── sena.pkg
├── sena.lock
├── apps/
│   ├── api/
│   │   └── sena.pkg
│   └── web/
│       └── sena.pkg
└── packages/
    ├── shared/
    │   └── sena.pkg
    └── ui/
        └── sena.pkg
```

The workspace configuration allows packages to share dependencies and participate in coordinated build and development operations.

Workspace commands include:

```bash
sena build --workspace
sena test --workspace
sena check --workspace
```

## Design Principles

The module and package system follows these principles:

- **No additional module files:** Each source file declares its own module.
- **Explicit organization:** Directory structures determine module hierarchies.
- **Clear namespaces:** Imported modules are accessed through their names or aliases.
- **Controlled visibility:** Declarations are private by default.
- **Modular architecture:** Modules organize code, while packages distribute it.
- **Consistent imports:** The same import syntax works for internal modules and external packages.
- **Simple dependency management:** Common package operations should require minimal configuration.
- **Reproducible builds:** The lockfile ensures consistent dependency resolution.
- **Secure distribution:** Package integrity and origins must be verifiable.
- **Integrated tooling:** Package management is a native part of the SENA development experience.
