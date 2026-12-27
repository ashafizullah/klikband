// Saving settings, and telling the rest of the app about it. Every page is
// built on its own, with its own copy of these files, so the app (app.ux)
// counts the changes for all of them: a page that saves a setting passes
// itself to reach the app, and an open page sees the count go up when the
// phone has sent something.
import storage from '@system.storage'

export function appOf(page) {
  try {
    return page.$app.$def || null
  } catch (e) {
    return null
  }
}

// Set by the app's own code (common/phone.js); pages reach it through the app
let appListener = null

export function onSettingsChange(listener) {
  appListener = listener
}

export function saveSetting(key, value, page) {
  const app = page ? appOf(page) : null
  storage.set({
    key,
    value,
    success: () => {
      if (appListener) appListener()
      else if (app && app.settingsChanged) app.settingsChanged()
    }
  })
}

// Goes up with every saved setting
export function settingsVersion(page) {
  const app = appOf(page)
  return app && app.settingsVersion ? app.settingsVersion() : 0
}

// Whether a setting was saved since the page last asked
export function settingsMoved(page) {
  const version = settingsVersion(page)
  const moved = page.settingsSeen !== undefined && version !== page.settingsSeen
  page.settingsSeen = version
  return moved
}

// For pages that do not refresh every second anyway: runs `reload` when a
// setting was saved while the page is shown. Start it in onShow and stop it in
// onHide and onDestroy.
export function followSettings(page, reload) {
  settingsMoved(page)
  clearInterval(page.settingsTimer)
  page.settingsTimer = setInterval(() => {
    if (settingsMoved(page)) reload()
  }, 1000)
}

export function unfollowSettings(page) {
  clearInterval(page.settingsTimer)
}
