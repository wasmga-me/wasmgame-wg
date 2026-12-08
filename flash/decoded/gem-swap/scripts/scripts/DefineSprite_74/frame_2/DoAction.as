stop();
this._visible = true;
if(_root.Localizer.Bonus.text != null)
{
   _root.Localizer.LocalizeButton("_root.aware.CoolText","Bonus");
   CoolTextEnglish._visible = false;
}
else
{
   CoolTextEnglish.gotoAndStop(2);
   CoolTextEnglish._visible = true;
   CoolText._visible = false;
}
