stop();
this._visible = true;
if(_root.Localizer.NoMoreMoves.text != null)
{
   _root.Localizer.LocalizeButton("_root.aware.CoolText","NoMoreMoves");
   CoolTextEnglish._visible = false;
}
else
{
   CoolTextEnglish.gotoAndStop(3);
   CoolTextEnglish._visible = true;
   CoolText._visible = false;
}
