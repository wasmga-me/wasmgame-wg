if(compTurn)
{
   if(tempSeq.length)
   {
      thisNum = Number(tempSeq.shift());
      Snd.gotoAndPlay(2 * thisNum + 2);
      tellTarget(thisNum)
      {
         play();
      }
   }
   else
   {
      compTurn = false;
      tempSeq = seq.slice();
      stop();
      Btns._visible = true;
   }
}
else
{
   seq.push(Math.floor(4 * Math.random()));
   tempSeq = seq.slice();
   compTurn = true;
}
