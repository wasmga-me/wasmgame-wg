function SetScore(num, diff, finished)
{
   btnCancel._visible = true;
   if(diff == 5)
   {
      if(finished)
      {
         btnSubmit._visible = false;
         desc.text = "You have beaten the fun mode! Well done :o)";
         playerName._visible = false;
      }
      else
      {
         btnSubmit._visible = false;
         desc.text = "You have failed to beat the fun mode! You didn\'t have enough fun.";
         playerName._visible = false;
      }
   }
   else if(diff == 4)
   {
      if(finished)
      {
         btnSubmit._visible = true;
         desc.text = "You have beaten the challenge! You may submit your score.";
         playerName._visible = true;
         Selection.setFocus("playerName");
      }
      else
      {
         btnSubmit._visible = false;
         desc.text = "You have failed to beat the challenge! You must beat the challenge to submit a score.";
         playerName._visible = false;
         Selection.setFocus("playerName");
      }
   }
   else if(num > 499 && _root.game.difficulty > 1)
   {
      btnSubmit._visible = true;
      desc.text = "You may submit your score by filling in your name and clicking submit.";
      playerName._visible = true;
      Selection.setFocus("playerName");
   }
   else if(_root.game.difficulty == 1)
   {
      btnSubmit._visible = false;
      playerName._visible = false;
      desc.text = "Play at a harder level to submit your scores. Click \'Reset\' and try again!";
   }
   else
   {
      btnSubmit._visible = false;
      playerName._visible = false;
      desc.text = "You have lost.\rClick \'Reset\' and try again!";
   }
   score.text = num;
   _visible = true;
}
this.filters = [new flash.filters.GlowFilter(16750848,0.8,10,10,2,3)];
