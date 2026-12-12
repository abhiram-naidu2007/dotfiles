// Runs only for the shortcut: activeTab gives access to that one tab, for that moment.
chrome.commands.onCommand.addListener((cmd, tab) => {
  if (cmd !== "hints" || !tab || tab.id === undefined) return;
  chrome.scripting.executeScript({ target: { tabId: tab.id }, files: ["hints.js"] }).catch(() => {});
});
chrome.runtime.onMessage.addListener((m, sender) => {
  if (m && m.open && /^https?:/.test(m.open)) {
    chrome.tabs.create({ url: m.open, active: false, index: sender.tab ? sender.tab.index + 1 : undefined });
  }
});
