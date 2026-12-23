// 本项目由 fileterm 二开而来。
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
    <BroadcastInputProvider desktopApi={model.shell.desktopApi} targets={model.workspace.sessionSendTargets}>
      <AppMainWorkspace model={model} />
      <AppModalPortals model={model} />
    </BroadcastInputProvider>
  )
}
