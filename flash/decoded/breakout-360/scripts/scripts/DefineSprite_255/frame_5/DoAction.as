i = 2;
while(25 >= i)
{
   duplicateMovieClip("_root.highscoreclip.content.scoreElement1","scoreElement" + i,16384 + i);
   _root.highscoreclip.content["scoreElement" + i]._y = _root.highscoreclip.content["scoreElement" + (i - 1)]._y + (_root.highscoreclip.content.scoreElement1._height - 5);
   i++;
}
dragbgn = _root.highscoreclip.drag._y;
contentbgn = _root.highscoreclip.content._y;
scroller = _root.highscoreclip.scrolllength._height;
i = 1;
while(25 >= i)
{
   if(my_score == _root.highscoreclip["score_" add i] and my_name == _root.highscoreclip["name_" add i])
   {
      highscorecomment = "You ranked number " add i add " out of the top 25 players!";
      i = 26;
   }
   else if(my_name ne "")
   {
      highscorecomment = "Sorry, you did\'nt earn a place in the top 25 players!";
   }
   else
   {
      highscorecomment = "";
   }
   i++;
}
stop();
