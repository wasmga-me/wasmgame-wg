function init()
{
   Btns._visible = false;
   seq = new Array();
   tempSeq = new Array();
   compTurn = false;
}
function check(num)
{
   thisNum = Number(tempSeq.shift());
   if(thisNum != num)
   {
      init();
      UL.gotoAndPlay(10);
      gotoAndPlay(19);
      tellTarget(thisNum)
      {
         nextFrame();
      }
      Snd.gotoAndPlay(10);
      return undefined;
   }
   if(tempSeq.length == 0)
   {
      Btns._visible = false;
      UL.gotoAndPlay(1);
      score++;
      gotoAndPlay(53);
   }
   tellTarget(num)
   {
      if(_currentframe != 1)
      {
         return undefined;
      }
      _root.Snd.gotoAndPlay(2 * num + 2);
      play();
   }
}
score = 0;
init();
gotoAndPlay(53);
