import type { AppViewModel } from './app-view-model'
import { AppMainWorkspace } from './app-main-workspace'
import { AppModalPortals } from './app-modal-portals'
import { AppStandaloneWindows } from './app-standalone-windows'
import { BroadcastInputProvider } from '../common/broadcast-input-context'

export function AppView({ model }: { model: AppViewModel }) {
  if (!model.route.isMainWorkspaceWindow) {
    return <AppStandaloneWindows model={model} />
  }

  return (
    <BroadcastInputProvider
      desktopApi={model.shell.desktopApi}
      targets={model.shell.workspace.tabs
        .filter((tab) => tab.sessionType !== 'ftp' && model.shell.workspace.sessions[tab.id]?.connected)
        .map((tab) => tab.id)}
    >
      <AppMainWorkspace model={model} />
      <AppModalPortals model={model} />
    </BroadcastInputProvider>
  )
}
