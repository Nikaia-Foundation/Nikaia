# The index of Nikaia's packages

One file for each package, `ba/base85n.toml` for `base85n`: who owns it, and
for each version where its sources are, at which commit, with which hash, and
which key signed it. The sources themselves stay in their authors'
repositories. The format, and the reasons for it, are in
[ADR-registry-v2](https://github.com/Nikaia-Foundation/Nikaia/blob/main/docs/specification/adr/adr-registry-v2.md).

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
before, or a reviewer has accepted a new package or a change of owners. It
waits 72 hours, so that the owners can object if the account was
taken over. A comment on the pull request names the time and, for a new key, the
accounts that own the package on `main`, so GitHub notifies them. After it the
version is merged at the next daily run. Pushing another commit starts the 72 hours
again.

You own the package and do not know the key? Say so on the pull request, and
whoever maintains this repository closes it. If it was opened from your account,
close it yourself, and remove the key from your GitHub account.

## What `review` means

A person decides. That is so for a new package, for a change of owners, and for
a version that is withdrawn (`yanked` or `removed`). The pull request gets the
label `review`. For a change of owners a comment names the accounts that own the
package on `main`, so GitHub notifies them and they can object.

The reviewers are the GitHub accounts in `reviewers.toml`, as it stands on
`main`. A reviewer accepts a pull request by approving it on GitHub: *Files
changed*, *Review changes*, *Approve*. Nobody merges by hand, since only what
the workflow has signed counts.

* The approval is for the newest commit of the pull request. Another commit
  pushed after it needs a new approval.
* Of each reviewer the newest answer counts. As long as one of them asks for
  changes, nothing is merged. A dismissed approval is none.
* Nobody accepts a pull request of their own.
* Every check must still be green.

An approval is picked up by the next daily run, or at once by a run of the
workflow `merge` started by hand. A withdrawn version is then merged. A new
package or a change of owners is merged once 72 hours have passed since its
newest commit was checked.

## The registry's signature

The workflow signs every merge with the registry's own SSH key. Its public key:

```
registry@packages.nikaia-lang.org ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGZHz6Ttoki6ugx2QoxjWjJV1emMFkRXP1IqA1F7mMcl
```

With that line in a file `signers`, this checks the newest merge:

```
git -c gpg.ssh.allowedSignersFile=signers verify-commit HEAD
```

## The workflows

`check.yml` builds and tests what a pull request proposes, without secrets.
`merge.yml` checks all the rest again, reads the reviews, merges and signs.
`pages.yml` writes the pages of
[packages.nikaia-lang.org](https://packages.nikaia-lang.org/) and deploys them as
`wrangler.jsonc` in the root says, after each merge.
All of them, and a `reviewers.toml` to start from, are written in the
[Nikaia repository](https://github.com/Nikaia-Foundation/Nikaia/tree/main/tools/registry/workflows)
and copied here, so a change to the workflows starts there. The names in
`reviewers.toml` are this repository's own.
