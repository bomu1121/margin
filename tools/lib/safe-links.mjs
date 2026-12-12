import { existsSync, lstatSync, unlinkSync } from "node:fs";

export function removeDirectoryLink(path) {
  if (!existsSync(path)) return false;
  if (!lstatSync(path).isSymbolicLink()) return false;
  unlinkSync(path);
  return true;
}
