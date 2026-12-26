# The index of Nikaia's packages

One file for each package, `ba/base85n.toml` for `base85n`: who owns it, and
for each version where its sources are, at which commit, with which hash, and
which key signed it. The sources themselves stay in their authors'
repositories. The format, and the reasons for it, are in
[ADR-registry-1](https://github.com/Nikaia-Foundation/Nikaia/blob/main/docs/specification/adr/adr-registry-1.md).

## How a version gets in

1. Fork this repository and clone the fork.
2. In the Nikaia repository, run the registry's tool on your package:

   ```
   nikaia run --project tools/registry -- publish PATH/TO/PACKAGE --index PATH/TO/FORK
   ```

   It checks that everything is committed and pushed, builds and tests the
   package, signs the tag `v<version>` with your SSH key, and pushes the
   version's entry to a branch of your fork. With `--dry-run` it pushes nothing
   and prints the entry.
3. Open the pull request at the address it prints, from the GitHub account that
   `owners` names. A pull request holds one version of one package.

The checks then fetch the commit, compare its hash and its manifest with the
entry, compare the tag's signature with the public keys GitHub lists for you,
and build and test the package. When all of that is right, the version is
merged without anyone doing more, unless it has to wait or to be reviewed.

A failed check says why in its log. Push the correction to the same branch.

## What `wait` means

The version is signed with a key that has signed no version of this package
before. It waits 72 hours, so that the owners can object if the account was
taken over. A comment on the pull request names the time. After it the version
is merged at the next daily run. Pushing another commit starts the 72 hours
again.

You own the package and do not know the key? Close the pull request, and remove
the key from your GitHub account.

## What `review` means

A person decides. That is so for a new package, for a change of owners, and for
a version that is withdrawn (`yanked` or `removed`). The pull request gets the
label `review`.

<!-- FILL IN: how a reviewer accepts a pull request, so that the workflow merges
and signs it. Not decided yet: until it is, `merge.yml` merges no pull request
whose verdict is `review`. -->

The reviewers:

<!-- FILL IN: the reviewers' names and GitHub accounts -->

## The registry's signature

The workflow signs every merge with the registry's own SSH key. Its public key:

<!-- FILL IN: the registry's public key, as one line of an `allowed_signers` file -->

With that line in a file `signers`, this checks the newest merge:

```
git -c gpg.ssh.allowedSignersFile=signers verify-commit HEAD
```

## The workflows

`check.yml` builds and tests what a pull request proposes, without secrets.
`merge.yml` checks all the rest again, merges and signs. Both are written in the
[Nikaia repository](https://github.com/Nikaia-Foundation/Nikaia/tree/main/tools/registry/workflows)
and copied here, so a change to them starts there.
