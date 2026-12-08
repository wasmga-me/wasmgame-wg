function SetEnabled(isEnabled, disabledFrame)
{
   Button.enabled = isEnabled;
   if(isEnabled)
   {
      gotoAndStop(1);
   }
   else if(disabledFrame != null)
   {
      gotoAndStop(disabledFrame);
   }
   else
   {
      gotoAndStop(3);
   }
}
UpText._visible = true;
OverText._visible = false;
DownText._visible = false;
stop();
