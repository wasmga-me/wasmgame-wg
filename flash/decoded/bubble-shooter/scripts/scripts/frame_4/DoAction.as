_root.vSC = int(_root.vSC);
_root.vBAnim = _root.vBAnim != "false";
_root.vAS = _root.vAS != "false";
_root.vSound = _root.vSound != "false";
_root.vLQ = _root.vLQ == "true";
if(_root.vLQ)
{
   _quality = "MEDIUM";
}
else
{
   _quality = "HIGH";
}
_root.aa = _root.aa == "true";
_root.vDD = int(_root.vDD);
_root.ColorMake(_root.vDColor);
_root.GetN();
_root.GetT();
_root.SetMainWC();
_root.SetVol();
removeMovieClip("ws");
_root.Start(false);
