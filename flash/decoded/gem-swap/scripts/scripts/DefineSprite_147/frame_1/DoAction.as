function SetEnabled(isEnabled)
{
   Button.enabled = isEnabled;
   if(isEnabled)
   {
      gotoAndStop(1);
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
