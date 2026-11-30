# SigmaOS-arch-repo-add

Add Arch Linux repositories to pacman.conf.

## Description

SigmaOS component for managing Arch Linux package repositories in pacman.conf. Provides CLI commands to add, remove, list, and render repository configurations.

## Features

- Repository management with multiple servers
- SigLevel configuration (Never, Optional, Required, Package, Database)
- Enable/disable repositories
- Render pacman.conf snippets
- JSON persistence at `$XDG_STATE_HOME/sigmaos/arch-repo-add.json`

## Usage

```bash
# Add a repository
sigmaos-arch-repo-add add core core https://archlinux.org/$repo/os/$arch

# List repositories
sigmaos-arch-repo-add list

# Render pacman.conf snippet
sigmaos-arch-repo-add render

# Remove a repository
sigmaos-arch-repo-add remove core
```

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-reflector](https://github.com/AaryanSinghChauhan09/SigmaOS-reflector)
- [SigmaOS-mkinitcpio](https://github.com/AaryanSinghChauhan09/SigmaOS-mkinitcpio)
