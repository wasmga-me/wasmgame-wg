class Util
{
   var _parent;
   var onMouseMove;
   var startDrag;
   var stopDrag;
   static var STAGEH = Stage.height;
   static var STAGEW = Stage.width;
   function Util()
   {
   }
   static function setXYPosition(myClip, xPos, yPos)
   {
      myClip._x = xPos;
      myClip._y = yPos;
   }
   static function myRandNbr(max)
   {
      var _loc1_ = Math.floor((max + 1) * Math.random());
      return _loc1_;
   }
   static function makeParentClipDraggable(myClip, updateOnMove, xMin, xMax, yMin, yMax)
   {
      myClip.onPress = function()
      {
         this._parent.startDrag(false,xMin,yMin,xMax,yMax);
         this.onMouseMove = function()
         {
            updateOnMove();
            updateAfterEvent();
         };
      };
      myClip.onRelease = function()
      {
         this._parent.stopDrag();
         this.onMouseMove = undefined;
      };
      myClip.onReleaseOutside = myClip.onRelease;
   }
   static function makeClipDraggable(myClip, updateOnMove, xMin, xMax, yMin, yMax)
   {
      myClip.onPress = function()
      {
         this.startDrag(false,xMin,yMin,xMax,yMax);
         this.onMouseMove = function()
         {
            updateOnMove();
            updateAfterEvent();
         };
      };
      myClip.onRelease = function()
      {
         this.stopDrag();
         this.onMouseMove = undefined;
      };
      myClip.onReleaseOutside = myClip.onRelease;
   }
}
