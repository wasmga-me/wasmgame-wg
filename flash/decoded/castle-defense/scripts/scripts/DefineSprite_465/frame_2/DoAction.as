var i = _parent.stickmin;
while(i < stickLoopMax)
{
   _parent.sticksA[i].move();
   i++;
}
var i = 0;
while(i < 5)
{
   if(_parent.kamikazees[i] != 0)
   {
      _parent.moveKamikazee(i);
   }
   i++;
}
var i = 1;
while(i < 5)
{
   eval("_parent.cloud" + i)._x -= _parent.cloudvel[i];
   i++;
}
if(_parent.ticks == _parent.stageticks)
{
   _parent.passedStage = 1;
   _parent.gotoAndPlay(24);
}
_parent.dispscore = _parent.score + _parent.totalscore;
_parent.dispkills = _parent.kills + _parent.totalkills;
