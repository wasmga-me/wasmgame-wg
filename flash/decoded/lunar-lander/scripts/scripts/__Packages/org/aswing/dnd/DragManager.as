class org.aswing.dnd.DragManager
{
   static var dragProxyMC;
   static var dropMotion;
   static var enteredComponent;
   static var mouseOffset;
   static var s_dragImage;
   static var s_dragInitiator;
   static var s_dragListener;
   static var s_sourceData;
   static var TYPE_NONE = 0;
   static var TYPE_MOVE = 1;
   static var TYPE_COPY = 2;
   static var DEFAULT_DROP_MOTION = new org.aswing.dnd.DirectlyRemoveMotion();
   static var DEFAULT_REJECT_DROP_MOTION = new org.aswing.dnd.RejectedMotion();
   static var s_isDragging = false;
   static var listeners = new Array();
   function DragManager()
   {
   }
   static function startDrag(dragInitiator, sourceData, dragImage, dragListener)
   {
      if(s_isDragging)
      {
         trace("/e/The last dragging action is not finished, can\'t start a new one!");
         throw new Error("/The last dragging action is not finished, can\'t start a new one!");
      }
      if(dragImage == undefined)
      {
         dragImage = new org.aswing.dnd.DefaultDragImage(dragInitiator);
      }
      s_isDragging = true;
      s_dragInitiator = dragInitiator;
      s_sourceData = sourceData;
      s_dragImage = dragImage;
      s_dragListener = dragListener;
      if(s_dragListener != null)
      {
         addDragListener(s_dragListener);
      }
      var _loc2_ = dragInitiator.getRootAncestorMovieClip();
      dragProxyMC.removeMovieClip();
      dragProxyMC = org.aswing.ElementCreater.getInstance().createMCWithName(_loc2_,"_aswing_drag_image_");
      var _loc5_ = dragInitiator.getGlobalLocation();
      var _loc1_ = _loc5_.clone();
      _loc2_.globalToLocal(_loc1_);
      dragProxyMC._x = _loc1_.x;
      dragProxyMC._y = _loc1_.y;
      dragImage.setCanvas(dragProxyMC);
      mouseOffset = new org.aswing.geom.Point(_loc2_._xmouse - _loc1_.x,_loc2_._ymouse - _loc1_.y);
      fireDragStartEvent(s_dragInitiator,s_sourceData,_loc5_);
      enteredComponent = null;
      dragProxyMC.startDrag(false);
      dragProxyMC.stopDrag();
      s_dragImage.switchToRejectImage();
      onMouseMove();
      Mouse.removeListener(org.aswing.dnd.DragManager);
      Mouse.addListener(org.aswing.dnd.DragManager);
   }
   static function addDragListener(lis)
   {
      listeners.push(lis);
   }
   static function removeDragListener(lis)
   {
      org.aswing.util.ArrayUtils.removeFromArray(listeners,lis);
   }
   static function setDropMotion(motion)
   {
      if(motion == null)
      {
         motion = DEFAULT_DROP_MOTION;
      }
      dropMotion = motion;
   }
   static function getCurrentDragImage()
   {
      return s_dragImage;
   }
   static function getCurrentDropTarget()
   {
      return getDropTarget(dragProxyMC);
   }
   static function getCurrentDropTargetMovieClip()
   {
      return getDropTargetMovieClip(dragProxyMC);
   }
   static function getCurrentDropTargetComponent()
   {
      return getDropTargetComponent(dragProxyMC);
   }
   static function getCurrentDropTargetDropTriggerComponent()
   {
      return getDropTargetDropTriggerComponent(dragProxyMC);
   }
   static function getDropTarget(draggingMC)
   {
      if(draggingMC == null)
      {
         return null;
      }
      draggingMC.startDrag(false);
      var target = eval(draggingMC._droptarget);
      draggingMC.stopDrag();
      return target;
   }
   static function getDropTargetMovieClip(draggingMC)
   {
      var _loc1_ = getDropTarget(draggingMC);
      if(_loc1_ == null)
      {
         return null;
      }
      if(org.aswing.util.ObjectUtils.isMovieClip(_loc1_))
      {
         return _loc1_;
      }
      return _loc1_._parent;
   }
   static function getDropTargetComponent(draggingMC)
   {
      var _loc1_ = getDropTargetMovieClip(draggingMC);
      if(_loc1_ != null)
      {
         return org.aswing.Component.getOwnerComponent(_loc1_);
      }
      return null;
   }
   static function getDropTargetDropTriggerComponent(draggingMC)
   {
      var _loc1_ = getDropTargetComponent(draggingMC);
      while(_loc1_ != null && !_loc1_.isDropTrigger())
      {
         _loc1_ = _loc1_.getParent();
      }
      return _loc1_;
   }
   static function onMouseMove()
   {
      var _loc1_ = moveDragingImageAndReturnGlobalPos();
      var _loc2_ = getCurrentDropTargetDropTriggerComponent();
      if(_loc2_ != enteredComponent)
      {
         if(enteredComponent != null)
         {
            s_dragImage.switchToRejectImage();
            fireDragExitEvent(s_dragInitiator,s_sourceData,_loc1_,enteredComponent);
            enteredComponent.fireDragExitEvent(s_dragInitiator,s_sourceData,_loc1_);
         }
         if(_loc2_ != null)
         {
            if(_loc2_.isDragAcceptableInitiator(s_dragInitiator))
            {
               s_dragImage.switchToAcceptImage();
            }
            fireDragEnterEvent(s_dragInitiator,s_sourceData,_loc1_,_loc2_);
            _loc2_.fireDragEnterEvent(s_dragInitiator,s_sourceData,_loc1_);
         }
         enteredComponent = _loc2_;
      }
      else if(enteredComponent != null)
      {
         fireDragOverringEvent(s_dragInitiator,s_sourceData,_loc1_,enteredComponent);
         enteredComponent.fireDragOverringEvent(s_dragInitiator,s_sourceData,_loc1_);
      }
   }
   static function onMouseUp()
   {
      drop();
   }
   static function onMouseDown()
   {
      drop();
   }
   static function drop()
   {
      var _loc1_ = moveDragingImageAndReturnGlobalPos();
      var _loc2_ = getDropTargetDropTriggerComponent(dragProxyMC);
      Mouse.removeListener(org.aswing.dnd.DragManager);
      s_isDragging = false;
      if(enteredComponent != null)
      {
         setDropMotion(DEFAULT_DROP_MOTION);
      }
      else
      {
         setDropMotion(DEFAULT_REJECT_DROP_MOTION);
      }
      fireDragDropEvent(s_dragInitiator,s_sourceData,_loc1_,enteredComponent);
      dropMotion.startMotionAndLaterRemove(s_dragInitiator,dragProxyMC);
      if(enteredComponent != null)
      {
         enteredComponent.fireDragDropEvent(s_dragInitiator,s_sourceData,_loc1_);
      }
      if(s_dragListener != null)
      {
         removeDragListener(s_dragListener);
      }
      s_dragImage = null;
      dragProxyMC = null;
      s_dragListener = null;
      s_sourceData = null;
      enteredComponent = null;
   }
   static function moveDragingImageAndReturnGlobalPos()
   {
      var _loc1_ = new org.aswing.geom.Point(dragProxyMC._parent._xmouse - mouseOffset.x,dragProxyMC._parent._ymouse - mouseOffset.y);
      dragProxyMC._x = _loc1_.x;
      dragProxyMC._y = _loc1_.y;
      dragProxyMC._parent.localToGlobal(_loc1_);
      return _loc1_;
   }
   static function fireDragStartEvent(dragInitiator, sourceData, pos)
   {
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < listeners.length)
      {
         _loc2_ = org.aswing.dnd.DragListener(listeners[_loc1_]);
         _loc2_.onDragStart(dragInitiator,sourceData,pos);
         _loc1_ = _loc1_ + 1;
      }
   }
   static function fireDragEnterEvent(dragInitiator, sourceData, pos, targetComponent)
   {
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < listeners.length)
      {
         _loc2_ = org.aswing.dnd.DragListener(listeners[_loc1_]);
         _loc2_.onDragEnter(dragInitiator,sourceData,pos,targetComponent);
         _loc1_ = _loc1_ + 1;
      }
   }
   static function fireDragOverringEvent(dragInitiator, sourceData, pos, targetComponent)
   {
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < listeners.length)
      {
         _loc2_ = org.aswing.dnd.DragListener(listeners[_loc1_]);
         _loc2_.onDragOverring(dragInitiator,sourceData,pos,targetComponent);
         _loc1_ = _loc1_ + 1;
      }
   }
   static function fireDragExitEvent(dragInitiator, sourceData, pos, targetComponent)
   {
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < listeners.length)
      {
         _loc2_ = org.aswing.dnd.DragListener(listeners[_loc1_]);
         _loc2_.onDragExit(dragInitiator,sourceData,pos,targetComponent);
         _loc1_ = _loc1_ + 1;
      }
   }
   static function fireDragDropEvent(dragInitiator, sourceData, pos, targetComponent)
   {
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < listeners.length)
      {
         _loc2_ = org.aswing.dnd.DragListener(listeners[_loc1_]);
         _loc2_.onDragDrop(dragInitiator,sourceData,pos,targetComponent);
         _loc1_ = _loc1_ + 1;
      }
   }
}
