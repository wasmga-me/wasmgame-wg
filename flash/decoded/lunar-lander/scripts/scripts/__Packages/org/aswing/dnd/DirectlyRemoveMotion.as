class org.aswing.dnd.DirectlyRemoveMotion implements org.aswing.dnd.DropMotion
{
   function DirectlyRemoveMotion()
   {
   }
   function startMotionAndLaterRemove(dragInitiator, dragMC)
   {
      dragMC.removeMovieClip();
   }
}
