if(action != "")
{
   gotoAndPlay(action);
}
else if(_parent.v.moving)
{
   gotoAndStop("marche");
   play();
}
else
{
   gotoAndStop("stop");
   play();
}
