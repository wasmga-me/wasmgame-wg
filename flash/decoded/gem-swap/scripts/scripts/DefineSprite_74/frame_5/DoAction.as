stop();
this._visible = true;
if(_root.Localizer.TimeIsUp.text != null)
{
   _root.Localizer.LocalizeButton("_root.aware.CoolText","TimeIsUp");
   CoolTextEnglish._visible = false;
}
else
{
   CoolTextEnglish.gotoAndStop(5);
   CoolTextEnglish._visible = true;
   CoolText._visible = false;
}
