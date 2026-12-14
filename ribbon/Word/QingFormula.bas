Attribute VB_Name = "QingFormula"
Option Explicit

' User-initiated focus only. No auto-open procedure or installation.
Public Sub ShowQingFormula()
    Dim title As String
    title = ChrW(&H8F7B) & ChrW(&H516C) & ChrW(&H5F0F) & " 3.2"
    On Error GoTo NotRunning
    AppActivate title
    Exit Sub
NotRunning:
    MsgBox "Please open QingFormula 3.2 first.", vbInformation, "QingFormula"
End Sub

Public Sub ShowQingFormulaRibbon(ByVal control As Office.IRibbonControl)
    ShowQingFormula
End Sub
