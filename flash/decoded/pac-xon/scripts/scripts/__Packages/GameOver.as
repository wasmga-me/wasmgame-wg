class GameOver extends MovieClip
{
   var bb;
   function GameOver()
   {
      super();
      this.bb.onPress = function()
      {
         this._parent._parent.NewContinue();
      };
   }
}
