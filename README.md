# SigmaOS-repo-conf

Add SigmaOS repositories to pacman.conf.

## Description

SigmaOS component for managing SigmaOS package repositories in pacman.conf. Provides CLI commands to add, remove, list, and render repository configurations.

## Features

- Repository management with multiple servers
- SigLevel configuration (Never, Optional, Required, Package, Database)
- Enable/disable repositories
- Render pacman.conf snippets
- JSON persistence at `$XDG_STATE_HOME/sigmaos/repo-conf.json`

## Usage

```bash
# Add a repository
sigmaos-repo-conf add core core https://mirror.sigmaos.org/$repo/os/$sigmaos

# List repositories
sigmaos-repo-conf list

# Render pacman.conf snippet
sigmaos-repo-conf render

# Remove a repository
sigmaos-repo-conf remove core
```

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-reflector](https://github.com/AaryanSinghChauhan09/SigmaOS-reflector)
- [SigmaOS-mkinitcpio](https://github.com/AaryanSinghChauhan09/SigmaOS-mkinitcpio)
