// Use only a locally configured, trusted installation. No document input.
var qingPath = "";
function showQingFormula() {
    if (!/^[A-Za-z]:\\[^"]+\\轻公式\.exe$/i.test(qingPath)) {
        alert("请在加载项 main.js 中配置轻公式.exe 的本地绝对路径。");
        return false;
    }
    if (typeof wps === "undefined" || !wps.OAAssist || !wps.OAAssist.ShellExecute) {
        alert("当前环境没有提供 OAAssist。请直接打开轻公式。");
        return false;
    }
    wps.OAAssist.ShellExecute(qingPath, "--activate");
    return true;
}
