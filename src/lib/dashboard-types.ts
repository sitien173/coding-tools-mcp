import type { WorkspaceGitSummaryDto } from "$lib/api/workspaces";
import type { WorkspaceProfile } from "$lib/types";

export interface DashboardWorkspaceRow {
  workspace: WorkspaceProfile;
  git: WorkspaceGitSummaryDto | null;
}
