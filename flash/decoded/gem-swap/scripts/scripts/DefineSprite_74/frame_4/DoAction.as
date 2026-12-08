stop();
this._visible = true;
if(_root.Localizer.GameOver.text != null)
{
   _root.Localizer.LocalizeButton("_root.aware.CoolText","GameOver");
   CoolTextEnglish._visible = false;
}
else
{
   CoolTextEnglish.gotoAndStop(4);
   CoolTextEnglish._visible = true;
   CoolText._visible = false;
}
