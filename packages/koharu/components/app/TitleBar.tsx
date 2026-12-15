'use client'

import * as Sentry from '@sentry/nextjs'
import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { FilePlus2, FolderOpen, LoaderCircle } from 'lucide-react'
import Image from 'next/image'
import { useState, type ComponentProps } from 'react'
import { useTranslation } from 'react-i18next'

import { AboutDialog } from '@/components/app/AboutDialog'
import { BatchDialog } from '@/components/app/BatchDialog'
import { useMacOS, WindowControls } from '@/components/app/WindowChrome'
import { zoomStep } from '@/components/editor/CanvasWorkspace'
import { removableLayers } from '@/lib/document'
import { send, useCommand, useImportPages, usePage, usePaste, useProject } from '@/lib/queries'
import { deleteSelection } from '@/lib/scene'
import { shortcutLabel, shortcuts } from '@/lib/shortcuts'
import { useKoharuStore } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'
import {
  Menubar,
  MenubarCheckboxItem,
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarShortcut,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
  MenubarTrigger as UiMenubarTrigger,
} from '@koharu/ui/components/menubar'
import { cn } from '@koharu/ui/lib/utils'

export function TitleBar() {
  const { t } = useTranslation()
  const [aboutOpen, setAboutOpen] = useState(false)
  const [batchOpen, setBatchOpen] = useState(false)
  const macOS = useMacOS()
  const project = useProject().data
  const pageQuery = usePage(Boolean(project))
  const pages = project?.pages ?? []
  const page = project ? (pageQuery.data ?? null) : null
  const pageNumber = page ? pages.findIndex((candidate) => candidate.id === page.id) + 1 : 0
  const history = project?.history
  const historyOpen = useKoharuStore((state) => state.historyOpen)
  const setHistoryOpen = useKoharuStore((state) => state.setHistoryOpen)
  const selectedLayers = useKoharuStore((state) => state.selectedLayers)
  const selectLayers = useKoharuStore((state) => state.selectLayers)
  const settingsOpen = useKoharuStore((state) => state.settingsOpen)
  const setSettingsOpen = useKoharuStore((state) => state.setSettingsOpen)
  // Undo, Redo, Select All Layers and Delete act on the editor's page, Paste shows the page it
  // adds there, and the View menu changes how the editor shows it, so, as their shortcuts, only
  // while it shows.
  const editing = !settingsOpen
  const { importPages, importing } = useImportPages()
  const paste = usePaste()
  const { run: exportProject, busy: exporting } = useCommand(
    ['export-project'],
    commands.export,
    'menu.export',
  )

  const psdLabels = {
    background: t('psd.background'),
    cleanup: t('psd.cleanup'),
    outline: t('psd.outline'),
  }

  /** Sentry's feedback form, in the interface's language; it leaves the page when it closes. */
  const sendFeedback = async () => {
    const feedback = Sentry.getFeedback()
    if (!feedback) return
    // The window, its native canvas included, goes with the feedback: the form's own
    // screenshot asks for a screen capture, which CEF refuses. The capture waits for the Help
    // menu to close and for CEF to paint the page without it, two frames after that.
    for (let frame = 0, clear = 0; frame < 30 && clear < 4; frame++) {
      await new Promise((resolve) => requestAnimationFrame(resolve))
      clear = document.querySelector('[role="menu"]') ? 0 : clear + 1
    }
    const image = new Uint8Array(await invoke<ArrayBuffer>('capture'))
    const attach = Sentry.getClient()?.on('preprocessEvent', (event, hint) => {
      if (event.type === 'feedback' && hint) {
        hint.attachments = [
          ...(hint.attachments ?? []),
          { filename: 'screenshot.png', data: image },
        ]
      }
    })
    const form = await feedback.createForm({
      formTitle: t('feedback.title'),
      nameLabel: t('feedback.name'),
      namePlaceholder: t('feedback.namePlaceholder'),
      emailLabel: t('feedback.email'),
      emailPlaceholder: t('feedback.emailPlaceholder'),
      messageLabel: t('feedback.message'),
      messagePlaceholder: t('feedback.messagePlaceholder'),
      isRequiredLabel: t('feedback.required'),
      submitButtonLabel: t('feedback.submit'),
      cancelButtonLabel: t('feedback.cancel'),
      successMessageText: t('feedback.sent'),
      errorEmptyMessageText: t('feedback.emptyMessage'),
      errorNoClientText: t('feedback.noClient'),
      errorTimeoutText: t('feedback.timeout'),
      errorForbiddenText: t('feedback.forbidden'),
      errorGenericText: t('feedback.failed'),
      onFormClose: () => {
        release()
        form.removeFromDom()
      },
      onFormSubmitted: () => release(),
    })
    // Keys typed in the form stay in it: the editor's shortcuts can't see into its shadow DOM
    // and would take them for the page's, deleting the selection on Backspace.
    const host = document.getElementById('sentry-feedback')
    const keep = (event: Event) => event.stopPropagation()
    host?.addEventListener('keydown', keep)
    host?.addEventListener('keyup', keep)
    const release = () => {
      attach?.()
      host?.removeEventListener('keydown', keep)
      host?.removeEventListener('keyup', keep)
    }
    form.appendToDom()
    form.open()
  }

  return (
    <>
      <header
        data-tauri-drag-region='deep'
        className='relative flex h-10 shrink-0 items-center bg-[var(--surface-titlebar)] text-[12px]'
      >
        {macOS ? (
          <div className='w-[84px] shrink-0' />
        ) : (
          <div className='relative z-10 flex h-full w-10 shrink-0 items-center justify-center rounded-br-lg'>
            {/* Its weight is in its top, its feet pale, so centred it reads 2 px above the
                menus' words; lowered by that to sit on their line. */}
            <Image
              className='pointer-events-none translate-y-0.5'
              src='/icon.png'
              alt='KoharuBatch'
              width={17}
              height={17}
              draggable={false}
              priority
            />
          </div>
        )}
        <Menubar className='relative z-10 h-full shrink-0 gap-0 border-0 bg-transparent p-0 shadow-none'>
          <MenubarMenu>
            <MenubarTrigger>{t('menu.file')}</MenubarTrigger>
            <MenubarContent>
              <MenubarSub>
                <MenubarSubTrigger disabled={!project || importing} aria-busy={importing}>
                  {importing && <LoaderCircle className='animate-spin' aria-hidden='true' />}
                  {importing ? t('navigator.importing') : t('menu.import')}
                </MenubarSubTrigger>
                <MenubarSubContent>
                  <MenubarItem disabled={importing} onClick={() => importPages('files')}>
                    <FilePlus2 />
                    {t('navigator.importFiles')}
                  </MenubarItem>
                  <MenubarItem disabled={importing} onClick={() => importPages('folder')}>
                    <FolderOpen />
                    {t('navigator.importFolder')}
                  </MenubarItem>
                </MenubarSubContent>
              </MenubarSub>
              <MenubarSub>
                <MenubarSubTrigger
                  disabled={!project || pages.length === 0 || exporting}
                  aria-busy={exporting}
                >
                  {exporting && <LoaderCircle className='animate-spin' aria-hidden='true' />}
                  {t('menu.export')}
                </MenubarSubTrigger>
                <MenubarSubContent>
                  {(['png', 'psd', 'cbz'] as const).map((format) => (
                    <MenubarItem
                      key={format}
                      disabled={exporting}
                      onClick={() => exportProject(format, psdLabels)}
                    >
                      {format.toUpperCase()}…
                    </MenubarItem>
                  ))}
                </MenubarSubContent>
              </MenubarSub>
              <MenubarSeparator />
              <MenubarItem onClick={() => setBatchOpen(true)}>
                <FolderOpen />
                {t('navigator.importFolderBatch')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem disabled={!project} onClick={() => send(commands.close)}>
                {t('menu.closeProject')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem onClick={() => setSettingsOpen(true)}>{t('menu.settings')}</MenubarItem>
            </MenubarContent>
          </MenubarMenu>

          <MenubarMenu>
            <MenubarTrigger>{t('menu.edit')}</MenubarTrigger>
            <MenubarContent>
              <MenubarItem
                disabled={!editing || !history || history.current === 0}
                onClick={() => send(commands.undo)}
              >
                {t('menu.undo')}
                <MenubarShortcut>{shortcutLabel(shortcuts.undo)}</MenubarShortcut>
              </MenubarItem>
              <MenubarItem
                disabled={!editing || !history || history.current >= history.steps.length}
                onClick={() => send(commands.redo)}
              >
                {t('menu.redo')}
                <MenubarShortcut>{shortcutLabel(shortcuts.redo)}</MenubarShortcut>
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem disabled={!editing || !project || importing} onClick={() => paste.run()}>
                {t('menu.paste')}
                <MenubarShortcut>{shortcutLabel(shortcuts.paste)}</MenubarShortcut>
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem
                disabled={!editing || !page}
                onClick={() => selectLayers(page?.layers.map((layer) => layer.id) ?? [])}
              >
                {t('menu.selectAllLayers')}
                <MenubarShortcut>{shortcutLabel(shortcuts.selectAll)}</MenubarShortcut>
              </MenubarItem>
              <MenubarItem
                disabled={
                  !editing || removableLayers(page?.layers ?? [], selectedLayers).length === 0
                }
                variant='destructive'
                onClick={() => send(deleteSelection, selectedLayers, page?.layers ?? [])}
              >
                {t('menu.delete')}
                <MenubarShortcut>{shortcutLabel(shortcuts.delete)}</MenubarShortcut>
              </MenubarItem>
              <MenubarSeparator />
              {/* Frees the GPU, as Photoshop's Edit → Purge frees memory. */}
              <MenubarItem onClick={() => send(commands.unload)}>
                {t('menu.unloadModels')}
              </MenubarItem>
            </MenubarContent>
          </MenubarMenu>

          <MenubarMenu>
            <MenubarTrigger>{t('menu.view')}</MenubarTrigger>
            <MenubarContent>
              <MenubarItem disabled={!editing || !page} onClick={() => zoomStep(1)}>
                {t('menu.zoomIn')}
                <MenubarShortcut>{shortcutLabel(shortcuts.zoomIn)}</MenubarShortcut>
              </MenubarItem>
              <MenubarItem disabled={!editing || !page} onClick={() => zoomStep(-1)}>
                {t('menu.zoomOut')}
                <MenubarShortcut>{shortcutLabel(shortcuts.zoomOut)}</MenubarShortcut>
              </MenubarItem>
              <MenubarItem disabled={!editing || !page} onClick={() => send(commands.fit)}>
                {t('menu.fit')}
                <MenubarShortcut>{shortcutLabel(shortcuts.fit)}</MenubarShortcut>
              </MenubarItem>
              <MenubarItem disabled={!editing || !page} onClick={() => send(commands.setZoom, 1)}>
                {t('menu.actualSize')}
                <MenubarShortcut>{shortcutLabel(shortcuts.actualSize)}</MenubarShortcut>
              </MenubarItem>
              <MenubarCheckboxItem
                disabled={!editing || !page}
                checked={historyOpen}
                onCheckedChange={setHistoryOpen}
                closeOnClick
              >
                {t('menu.history')}
              </MenubarCheckboxItem>
            </MenubarContent>
          </MenubarMenu>

          <MenubarMenu>
            <MenubarTrigger>{t('menu.help')}</MenubarTrigger>
            <MenubarContent>
              <MenubarItem
                onClick={() =>
                  void openUrl('https://github.com/koharu-rs/koharu').catch(() => undefined)
                }
              >
                {t('menu.github')}
              </MenubarItem>
              <MenubarItem
                onClick={() => void openUrl('https://discord.gg/mHvHkxGnUY').catch(() => undefined)}
              >
                {t('menu.discord')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem
                onClick={() =>
                  void openUrl('https://github.com/sponsors/mayocream').catch(() => undefined)
                }
              >
                {t('menu.donate')}
              </MenubarItem>
              <MenubarItem onClick={() => void sendFeedback().catch(() => undefined)}>
                {t('menu.feedback')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem onClick={() => setAboutOpen(true)}>{t('menu.about')}</MenubarItem>
            </MenubarContent>
          </MenubarMenu>
        </Menubar>

        <div className='min-w-0 flex-1' />
        <div className='pointer-events-none absolute inset-y-0 left-1/2 flex max-w-[40vw] min-w-16 -translate-x-1/2 items-center justify-center px-3 text-[11px] text-muted-foreground select-none'>
          {project ? (
            <span className='truncate'>
              <span className='font-medium text-foreground'>{project.name}</span>
              {page && (
                <>
                  <span className='mx-2'>/</span>
                  <span>{t('navigator.pageNumber', { number: pageNumber })}</span>
                </>
              )}
            </span>
          ) : (
            <span>KoharuBatch</span>
          )}
        </div>

        {!macOS && <WindowControls />}
      </header>
      <AboutDialog open={aboutOpen} onOpenChange={setAboutOpen} />
      <BatchDialog open={batchOpen} onOpenChange={setBatchOpen} />
    </>
  )
}

function MenubarTrigger({ className, ...props }: ComponentProps<typeof UiMenubarTrigger>) {
  return (
    <UiMenubarTrigger
      className={cn(
        'h-6 px-1.5 text-[11px] text-muted-foreground transition-colors hover:bg-primary/10 hover:text-muted-foreground aria-expanded:bg-primary/10 aria-expanded:text-muted-foreground',
        className,
      )}
      {...props}
    />
  )
}
