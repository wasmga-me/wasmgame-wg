class org.aswing.overflow.JList extends org.aswing.ChildrenMaskedContainer implements org.aswing.event.ListDataListener, org.aswing.LayoutManager, org.aswing.Viewportable
{
   var addEventListener;
   var append;
   var autoDragAndDropType;
   var cellFactory;
   var cellPrefferSizes;
   var cells;
   var comToCellMap;
   var createEventObj;
   var createMovieClip;
   var dispatchEvent;
   var dndAutoScrollTimer;
   var dndInsertPosition;
   var dndListener;
   var dnd_line_mc;
   var fireStateChanged;
   var firstVisibleIndex;
   var getComponent;
   var getComponentCount;
   var getHeight;
   var getInsets;
   var getMousePosition;
   var getSize;
   var getWidth;
   var horizontalBlockIncrement;
   var horizontalUnitIncrement;
   var isDragAcceptableInitiator;
   var isEnabled;
   var itemHandler;
   var lastVisibleIndex;
   var layout;
   var maxWidthCell;
   var model;
   var parent;
   var preferredWidthWhenNoCount;
   var remove;
   var removeEventListener;
   var repaint;
   var requestFocus;
   var revalidate;
   var selectionBackground;
   var selectionForeground;
   var selectionListener;
   var selectionModel;
   var setDragEnabled;
   var setDropTrigger;
   var setName;
   var setSize;
   var tracksWidth;
   var valid;
   var verticalBlockIncrement;
   var verticalUnitIncrement;
   var viewHeight;
   var viewPosition;
   var viewWidth;
   var visibleCellWidth;
   var visibleRowCount;
   static var ON_STATE_CHANGED = "onStateChanged";
   static var ON_SELECTION_CHANGED = org.aswing.DefaultListSelectionModel.ON_SELECTION_CHANGED;
   static var ON_LIST_SCROLL = "onListScroll";
   static var ON_ITEM_PRESS = "onItemPress";
   static var ON_ITEM_RELEASE = "onItemRelease";
   static var ON_ITEM_RELEASEOUTSIDE = "onItemReleaseOutSide";
   static var ON_ITEM_ROLLOVER = "onItemRollOver";
   static var ON_ITEM_ROLLOUT = "onItemRollOut";
   static var ON_ITEM_CLICKED = "onItemClicked";
   static var SINGLE_SELECTION = org.aswing.DefaultListSelectionModel.SINGLE_SELECTION;
   static var MULTIPLE_SELECTION = org.aswing.DefaultListSelectionModel.MULTIPLE_SELECTION;
   static var DND_NONE = org.aswing.dnd.DragManager.TYPE_NONE;
   static var DND_MOVE = org.aswing.dnd.DragManager.TYPE_MOVE;
   static var DND_COPY = org.aswing.dnd.DragManager.TYPE_COPY;
   var firstVisibleIndexOffset = 0;
   var lastVisibleIndexOffset = 0;
   function JList(listData, cellFactory)
   {
      super();
      this.setName("JList");
      this.layout = this;
      this.viewPosition = new org.aswing.geom.Point(0,0);
      this.selectionListener = new Object();
      this.selectionListener[ON_SELECTION_CHANGED] = org.aswing.util.Delegate.create(this,this.__selectionListener);
      this.setSelectionModel(new org.aswing.DefaultListSelectionModel());
      this.firstVisibleIndex = 0;
      this.lastVisibleIndex = 0;
      this.firstVisibleIndexOffset = 0;
      this.lastVisibleIndexOffset = 0;
      this.visibleRowCount = -1;
      this.visibleCellWidth = -1;
      this.preferredWidthWhenNoCount = 20;
      this.tracksWidth = false;
      this.viewWidth = 0;
      this.viewHeight = 0;
      this.maxWidthCell = null;
      this.cellPrefferSizes = new org.aswing.util.HashMap();
      this.comToCellMap = new org.aswing.util.HashMap();
      this.cells = new org.aswing.util.Vector();
      this.model = null;
      this.autoDragAndDropType = DND_NONE;
      this.initItemHandler();
      if(cellFactory == undefined)
      {
         cellFactory = new org.aswing.DefaultListCellFactory(true);
      }
      this.cellFactory = cellFactory;
      var _loc3_;
      if(listData instanceof org.aswing.ListModel)
      {
         this.setModel(org.aswing.ListModel(listData));
      }
      else
      {
         _loc3_ = listData;
         if(_loc3_ instanceof Array)
         {
            this.setListData(_loc3_);
         }
         else
         {
            this.setListData(null);
         }
      }
      this.updateUI();
   }
   function updateUI()
   {
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.cells.size())
      {
         _loc3_ = org.aswing.ListCell(this.cells["get"](_loc2_));
         _loc3_.getCellComponent().updateUI();
         _loc2_ = _loc2_ + 1;
      }
      this.setUI(org.aswing.plaf.ListUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "ListUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicListUI;
   }
   function setLayout(layout)
   {
      trace("Can not set layout to JList, its layout is itself");
      throw new Error("Can not set layout to JList, its layout is itself");
   }
   function setListData(ld)
   {
      var _loc2_ = new org.aswing.VectorListModel(ld);
      this.setModel(_loc2_);
   }
   function setModel(m)
   {
      if(m == null)
      {
         return undefined;
      }
      if(m != this.model)
      {
         this.model.removeListDataListener(this);
         this.model = m;
         this.model.addListDataListener(this);
         this.updateListView();
      }
   }
   function getModel()
   {
      return this.model;
   }
   function setSelectionModel(m)
   {
      if(m != null && m != this.selectionModel)
      {
         this.selectionModel.removeEventListener(this.selectionListener);
         this.selectionModel = m;
         this.selectionModel.addEventListener(this.selectionListener);
      }
   }
   function getSelectionModel()
   {
      return this.selectionModel;
   }
   function getCellFactory()
   {
      return this.cellFactory;
   }
   function setCellFactory(newFactory)
   {
      this.cellFactory = newFactory;
      this.removeAllCells();
      this.updateListView();
   }
   function addSelectionListener(func, obj)
   {
      return this.addEventListener(ON_SELECTION_CHANGED,func,obj);
   }
   function getPreferredCellWidthWhenNoCount()
   {
      return this.preferredWidthWhenNoCount;
   }
   function setPreferredCellWidthWhenNoCount(preferredWidthWhenNoCount)
   {
      this.preferredWidthWhenNoCount = preferredWidthWhenNoCount;
   }
   function updateListView()
   {
      this.createCells();
      this.validateCells();
   }
   function clearSelection()
   {
      this.getSelectionModel().clearSelection();
   }
   function setSelectionMode(sm)
   {
      this.getSelectionModel().setSelectionMode(sm);
   }
   function getSelectionMode()
   {
      return this.getSelectionModel().getSelectionMode();
   }
   function getSelectionForeground()
   {
      return this.selectionForeground;
   }
   function setSelectionForeground(selectionForeground)
   {
      var _loc2_ = this.selectionForeground;
      this.selectionForeground = selectionForeground;
      if(!selectionForeground.equals(_loc2_))
      {
         this.repaint();
         this.validateCells();
      }
   }
   function getSelectionBackground()
   {
      return this.selectionBackground;
   }
   function setSelectionBackground(selectionBackground)
   {
      var _loc2_ = this.selectionBackground;
      this.selectionBackground = selectionBackground;
      if(!selectionBackground.equals(_loc2_))
      {
         this.repaint();
         this.validateCells();
      }
   }
   function getAnchorSelectionIndex()
   {
      return this.getSelectionModel().getAnchorSelectionIndex();
   }
   function getLeadSelectionIndex()
   {
      return this.getSelectionModel().getLeadSelectionIndex();
   }
   function setSelectionInterval(index0, index1)
   {
      this.getSelectionModel().setSelectionInterval(index0,index1);
   }
   function addSelectionInterval(index0, index1)
   {
      this.getSelectionModel().addSelectionInterval(index0,index1);
   }
   function removeSelectionInterval(index0, index1)
   {
      this.getSelectionModel().removeSelectionInterval(index0,index1);
   }
   function selectAll()
   {
      this.setSelectionInterval(0,this.getModel().getSize() - 1);
   }
   function getSelectedIndex()
   {
      return this.getSelectionModel().getMinSelectionIndex();
   }
   function isSelectionEmpty()
   {
      return this.getSelectionModel().isSelectionEmpty();
   }
   function getSelectedIndices()
   {
      var _loc4_ = new Array();
      var _loc3_ = this.getSelectionModel();
      var _loc6_ = _loc3_.getMinSelectionIndex();
      var _loc5_ = _loc3_.getMaxSelectionIndex();
      if(_loc6_ < 0 || _loc5_ < 0 || this.isSelectionEmpty())
      {
         return _loc4_;
      }
      var _loc2_ = _loc6_;
      while(_loc2_ <= _loc5_)
      {
         if(_loc3_.isSelectedIndex(_loc2_))
         {
            _loc4_.push(_loc2_);
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function isSelectedIndex(index)
   {
      return this.getSelectionModel().isSelectedIndex(index);
   }
   function getSelectedValue()
   {
      var _loc2_ = this.getSelectedIndex();
      if(_loc2_ < 0)
      {
         return null;
      }
      return this.model.getElementAt(_loc2_);
   }
   function getSelectedValues()
   {
      var _loc4_ = new Array();
      var _loc3_ = this.getSelectionModel();
      var _loc6_ = _loc3_.getMinSelectionIndex();
      var _loc5_ = _loc3_.getMaxSelectionIndex();
      if(_loc6_ < 0 || _loc5_ < 0 || this.isSelectionEmpty())
      {
         return _loc4_;
      }
      var _loc7_ = this.getModel();
      var _loc2_ = _loc6_;
      while(_loc2_ <= _loc5_)
      {
         if(_loc3_.isSelectedIndex(_loc2_))
         {
            _loc4_.push(_loc7_.getElementAt(_loc2_));
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function setSelectedIndex(index)
   {
      if(index >= this.getModel().getSize())
      {
         return undefined;
      }
      this.getSelectionModel().setSelectionInterval(index,index);
   }
   function setSelectedIndices(indices)
   {
      var _loc4_ = this.getSelectionModel();
      _loc4_.clearSelection();
      var _loc5_ = this.getModel().getSize();
      var _loc2_ = 0;
      while(_loc2_ < indices.length)
      {
         if(indices[_loc2_] < _loc5_)
         {
            _loc4_.addSelectionInterval(indices[_loc2_],indices[_loc2_]);
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function setSelectedValue(value)
   {
      var _loc3_ = this.model.getSize();
      var _loc2_ = 0;
      while(_loc2_ < _loc3_)
      {
         if(this.model.getElementAt(_loc2_) == value)
         {
            this.setSelectedIndex(_loc2_);
            return undefined;
         }
         _loc2_ = _loc2_ + 1;
      }
      this.setSelectedIndex(-1);
   }
   function setSelectedValues(values)
   {
      var _loc5_ = this.getSelectionModel();
      _loc5_.clearSelection();
      var _loc6_ = this.getModel().getSize();
      var _loc3_ = 0;
      var _loc2_;
      while(_loc3_ < values.length)
      {
         _loc2_ = 0;
         while(_loc2_ < _loc6_)
         {
            if(values[_loc3_] == this.getModel().getElementAt(_loc2_))
            {
               _loc5_.addSelectionInterval(_loc2_,_loc2_);
               break;
            }
            _loc2_ = _loc2_ + 1;
         }
         _loc3_ = _loc3_ + 1;
      }
   }
   function ensureIndexIsVisible(index)
   {
      if(index <= this.getFirstVisibleIndex())
      {
         this.setFirstVisibleIndex(index);
      }
      else if(index >= this.getLastVisibleIndex())
      {
         this.setLastVisibleIndex(index);
      }
   }
   function getFirstVisibleIndex()
   {
      return this.firstVisibleIndex;
   }
   function setFirstVisibleIndex(index)
   {
      var _loc8_ = this.getCellFactory();
      var _loc10_ = this.getModel();
      var _loc7_ = this.getViewPosition();
      var _loc6_;
      var _loc5_;
      var _loc2_;
      var _loc4_;
      var _loc3_;
      if(_loc8_.isAllCellHasSameHeight() || _loc8_.isShareCells())
      {
         _loc7_.y = index * _loc8_.getCellHeight();
      }
      else
      {
         _loc6_ = Math.min(this.cells.getSize() - 1,index);
         _loc5_ = 0;
         _loc2_ = 0;
         while(_loc2_ < _loc6_)
         {
            _loc4_ = org.aswing.ListCell(this.cells["get"](_loc2_));
            _loc3_ = this.getCachedCellPreferSize(_loc4_);
            if(_loc3_ == null)
            {
               _loc3_ = _loc4_.getCellComponent().getPreferredSize();
               trace("Warnning : cell size not cached index = " + _loc2_ + ", value = " + _loc4_.getCellValue());
            }
            _loc5_ += _loc3_.height;
            _loc2_ = _loc2_ + 1;
         }
         _loc7_.y = _loc5_;
      }
      _loc7_.y = Math.max(0,Math.min(this.getViewMaxPos().y,_loc7_.y));
      this.setViewPosition(_loc7_);
   }
   function getLastVisibleIndex()
   {
      return this.lastVisibleIndex;
   }
   function setLastVisibleIndex(index)
   {
      var _loc8_ = this.getCellFactory();
      var _loc10_ = this.getModel();
      var _loc7_ = this.getViewPosition();
      var _loc6_;
      var _loc5_;
      var _loc2_;
      var _loc4_;
      var _loc3_;
      if(_loc8_.isAllCellHasSameHeight() || _loc8_.isShareCells())
      {
         _loc7_.y = (index + 1) * _loc8_.getCellHeight() - this.getExtentSize().height;
      }
      else
      {
         _loc6_ = Math.min(this.cells.getSize(),index + 2);
         _loc5_ = 0;
         _loc2_ = 0;
         while(_loc2_ < _loc6_)
         {
            _loc4_ = org.aswing.ListCell(this.cells["get"](_loc2_));
            _loc3_ = this.getCachedCellPreferSize(_loc4_);
            if(_loc3_ == null)
            {
               _loc3_ = _loc4_.getCellComponent().getPreferredSize();
               trace("Warnning : cell size not cached index = " + _loc2_ + ", value = " + _loc4_.getCellValue());
            }
            _loc5_ += _loc3_.height;
            _loc2_ = _loc2_ + 1;
         }
         _loc7_.y = _loc5_ - this.getExtentSize().height;
      }
      _loc7_.y = Math.max(0,Math.min(this.getViewMaxPos().y,_loc7_.y));
      this.setViewPosition(_loc7_);
   }
   function getVisibleRowCount()
   {
      return this.visibleRowCount;
   }
   function setVisibleRowCount(c)
   {
      if(c != this.visibleRowCount)
      {
         this.visibleRowCount = c;
         this.revalidate();
      }
   }
   function getVisibleCellWidth()
   {
      return this.visibleCellWidth;
   }
   function setVisibleCellWidth(w)
   {
      if(w != this.visibleCellWidth)
      {
         this.visibleCellWidth = w;
         this.revalidate();
      }
   }
   function setTracksWidth(b)
   {
      if(b != this.tracksWidth)
      {
         this.tracksWidth = b;
      }
   }
   function isTracksWidth()
   {
      return this.tracksWidth;
   }
   function scrollToBottomLeft()
   {
      this.setViewPosition(new org.aswing.geom.Point(0,1.7976931348623157e+308));
   }
   function scrollToBottomRight()
   {
      this.setViewPosition(new org.aswing.geom.Point(1.7976931348623157e+308,1.7976931348623157e+308));
   }
   function scrollToTopLeft()
   {
      this.setViewPosition(new org.aswing.geom.Point(0,0));
   }
   function scrollToTopRight()
   {
      this.setViewPosition(new org.aswing.geom.Point(1.7976931348623157e+308,0));
   }
   function setEnabled(b)
   {
      var _loc6_;
      var _loc3_;
      var _loc4_;
      if(b != this.isEnabled())
      {
         _loc6_ = this.getComponentCount();
         _loc3_ = _loc6_ - 1;
         while(_loc3_ >= 0)
         {
            _loc4_ = this.getComponent(_loc3_);
            _loc4_.setEnabled(b);
            _loc3_ = _loc3_ - 1;
         }
         this.repaint();
      }
      super.setEnabled(b);
   }
   function setAutoDragAndDropType(type)
   {
      this.autoDragAndDropType = type;
      if(this.dndListener == null)
      {
         this.dndListener = new Object();
         this.dndListener[org.aswing.Component.ON_DRAG_RECOGNIZED] = org.aswing.util.Delegate.create(this,this.____onDragRecognized);
         this.dndListener[org.aswing.Component.ON_DRAG_ENTER] = org.aswing.util.Delegate.create(this,this.____onDragEnter);
         this.dndListener[org.aswing.Component.ON_DRAG_OVERRING] = org.aswing.util.Delegate.create(this,this.____onDragOverring);
         this.dndListener[org.aswing.Component.ON_DRAG_EXIT] = org.aswing.util.Delegate.create(this,this.____onDragExit);
         this.dndListener[org.aswing.Component.ON_DRAG_DROP] = org.aswing.util.Delegate.create(this,this.____onDragDrop);
      }
      this.removeEventListener(this.dndListener);
      if(this.isAutoDragAndDropAllown())
      {
         this.setDropTrigger(true);
         this.setDragEnabled(true);
         this.addEventListener(this.dndListener);
      }
      else
      {
         this.setDropTrigger(false);
         this.setDragEnabled(false);
      }
   }
   function getAutoDragAndDropType()
   {
      return this.autoDragAndDropType;
   }
   function isAutoDragAndDropAllown()
   {
      return this.autoDragAndDropType == DND_MOVE || this.autoDragAndDropType == DND_COPY;
   }
   function isAutoDnDInitiatorAllown()
   {
      if(!this.isAutoDragAndDropAllown())
      {
         return false;
      }
      if(!this.isMutableModel())
      {
         return this.autoDragAndDropType == DND_COPY;
      }
      return true;
   }
   function isAutoDnDDropTargetAllown()
   {
      return this.isAutoDragAndDropAllown() && this.isMutableModel();
   }
   function addCellToContainer(cell)
   {
      cell.getCellComponent().setFocusable(false);
      this.append(cell.getCellComponent());
      this.comToCellMap.put(cell.getCellComponent().getID(),cell);
      cell.getCellComponent().addEventListener(this.itemHandler);
   }
   function removeCellFromeContainer(cell)
   {
      this.remove(cell.getCellComponent());
      this.comToCellMap.remove(cell.getCellComponent().getID());
      cell.getCellComponent().removeEventListener(this.itemHandler);
   }
   function checkCreateCellsWhenShareCells()
   {
      this.createCellsWhenShareCells();
   }
   function createCellsWhenShareCells()
   {
      var _loc7_ = this.getCellFactory().getCellHeight();
      var _loc6_ = Math.floor(this.getExtentSize().height / _loc7_) + 2;
      this.viewWidth = this.getPreferredCellWidthWhenNoCount();
      this.viewHeight = this.getModel().getSize() * _loc7_;
      if(this.cells.getSize() == _loc6_)
      {
         return undefined;
      }
      var _loc9_ = this.getWidth();
      var _loc5_;
      var _loc2_;
      var _loc3_;
      var _loc8_;
      var _loc4_;
      if(this.cells.getSize() < _loc6_)
      {
         _loc5_ = _loc6_ - this.cells.getSize();
         _loc2_ = 0;
         while(_loc2_ < _loc5_)
         {
            _loc3_ = this.createNewCell();
            this.addCellToContainer(_loc3_);
            this.cells.append(_loc3_);
            _loc2_ = _loc2_ + 1;
         }
      }
      else if(this.cells.getSize() > _loc6_)
      {
         _loc8_ = _loc6_;
         _loc4_ = this.cells.removeRange(_loc8_,this.cells.getSize() - 1);
         _loc2_ = 0;
         while(_loc2_ < _loc4_.length)
         {
            _loc3_ = org.aswing.ListCell(_loc4_[_loc2_]);
            this.removeCellFromeContainer(_loc3_);
            _loc2_ = _loc2_ + 1;
         }
      }
   }
   function createCellsWhenNotShareCells()
   {
      var _loc13_ = this.getCellFactory();
      var _loc6_ = this.getModel();
      var _loc5_ = 0;
      var _loc7_ = 0;
      var _loc8_ = _loc13_.isAllCellHasSameHeight();
      var _loc10_ = _loc6_.getSize();
      var _loc11_ = this.cells.getSize();
      this.cellPrefferSizes.clear();
      var _loc12_ = Math.min(_loc10_,_loc11_);
      var _loc4_ = 0;
      var _loc3_;
      var _loc2_;
      while(_loc4_ < _loc12_)
      {
         _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
         _loc3_.setCellValue(_loc6_.getElementAt(_loc4_));
         _loc2_ = _loc3_.getCellComponent().getPreferredSize();
         this.cellPrefferSizes.put(_loc3_.getCellComponent().getID(),_loc2_);
         if(_loc2_.width > _loc5_)
         {
            _loc5_ = _loc2_.width;
            this.maxWidthCell = _loc3_;
         }
         if(!_loc8_)
         {
            _loc7_ += _loc2_.height;
         }
         _loc4_ = _loc4_ + 1;
      }
      var _loc9_;
      if(_loc10_ > _loc11_)
      {
         _loc4_ = _loc11_;
         while(_loc4_ < _loc10_)
         {
            _loc3_ = this.createNewCell();
            this.cells.append(_loc3_);
            _loc3_.setCellValue(_loc6_.getElementAt(_loc4_));
            this.addCellToContainer(_loc3_);
            _loc2_ = _loc3_.getCellComponent().getPreferredSize();
            this.cellPrefferSizes.put(_loc3_.getCellComponent().getID(),_loc2_);
            if(_loc2_.width > _loc5_)
            {
               _loc5_ = _loc2_.width;
               this.maxWidthCell = _loc3_;
            }
            if(!_loc8_)
            {
               _loc7_ += _loc2_.height;
            }
            _loc4_ = _loc4_ + 1;
         }
      }
      else if(_loc10_ < _loc11_)
      {
         _loc9_ = this.cells.removeRange(_loc10_,_loc11_ - 1);
         _loc4_ = 0;
         while(_loc4_ < _loc9_.length)
         {
            _loc3_ = org.aswing.ListCell(_loc9_[_loc4_]);
            _loc3_.getCellComponent().removeFromContainer();
            this.removeCellFromeContainer(_loc3_);
            this.cellPrefferSizes.remove(_loc3_.getCellComponent().getID());
            _loc4_ = _loc4_ + 1;
         }
      }
      if(_loc8_)
      {
         _loc7_ = _loc6_.getSize() * _loc13_.getCellHeight();
      }
      this.viewWidth = _loc5_;
      this.viewHeight = _loc7_;
   }
   function createNewCell()
   {
      return this.getCellFactory().createNewCell();
   }
   function createCells()
   {
      if(this.getCellFactory().isShareCells())
      {
         this.createCellsWhenShareCells();
      }
      else
      {
         this.createCellsWhenNotShareCells();
      }
   }
   function removeAllCells()
   {
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.cells.getSize())
      {
         _loc3_ = org.aswing.ListCell(this.cells["get"](_loc2_));
         _loc3_.getCellComponent().removeFromContainer();
         _loc2_ = _loc2_ + 1;
      }
      this.cells.clear();
   }
   function validateCells()
   {
      this.revalidate();
   }
   function getVerticalUnitIncrement()
   {
      if(this.verticalUnitIncrement != undefined)
      {
         return this.verticalUnitIncrement;
      }
      if(this.getCellFactory().isAllCellHasSameHeight())
      {
         return this.getCellFactory().getCellHeight();
      }
      return 1;
   }
   function getVerticalBlockIncrement()
   {
      if(this.verticalBlockIncrement != undefined)
      {
         return this.verticalBlockIncrement;
      }
      if(this.getCellFactory().isAllCellHasSameHeight())
      {
         return this.getExtentSize().height - this.getCellFactory().getCellHeight();
      }
      return this.getExtentSize().height - 10;
   }
   function getHorizontalUnitIncrement()
   {
      if(this.horizontalUnitIncrement == undefined)
      {
         return 1;
      }
      return this.horizontalUnitIncrement;
   }
   function getHorizontalBlockIncrement()
   {
      if(this.horizontalBlockIncrement == undefined)
      {
         return this.getExtentSize().width - 1;
      }
      return this.horizontalBlockIncrement;
   }
   function setVerticalUnitIncrement(increment)
   {
      if(this.verticalUnitIncrement != increment)
      {
         this.verticalUnitIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setVerticalBlockIncrement(increment)
   {
      if(this.verticalBlockIncrement != increment)
      {
         this.verticalBlockIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setHorizontalUnitIncrement(increment)
   {
      if(this.horizontalUnitIncrement != increment)
      {
         this.horizontalUnitIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setHorizontalBlockIncrement(increment)
   {
      if(this.horizontalBlockIncrement != increment)
      {
         this.horizontalBlockIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setViewportTestSize(s)
   {
      this.setSize(s);
   }
   function getExtentSize()
   {
      return this.getInsets().getInsideSize(this.getSize());
   }
   function getViewSize()
   {
      var _loc2_ = !this.isTracksWidth() ? this.viewWidth : this.getExtentSize().width;
      return new org.aswing.geom.Dimension(_loc2_,this.viewHeight);
   }
   function getViewPosition()
   {
      return new org.aswing.geom.Point(this.viewPosition.x,this.viewPosition.y);
   }
   function setViewPosition(p)
   {
      this.restrictionViewPos(p);
      if(!this.viewPosition.equals(p))
      {
         this.viewPosition.setLocation(p);
         this.fireStateChanged();
         this.valid = false;
         org.aswing.RepaintManager.getInstance().addInvalidRootComponent(this);
      }
   }
   function scrollRectToVisible(contentRect)
   {
      this.setViewPosition(new org.aswing.geom.Point(contentRect.x,contentRect.y));
   }
   function restrictionViewPos(p)
   {
      var _loc3_ = this.getViewMaxPos();
      p.x = Math.max(0,Math.min(_loc3_.x,p.x));
      p.y = Math.max(0,Math.min(_loc3_.y,p.y));
      return p;
   }
   function getViewMaxPos()
   {
      var _loc4_ = this.getExtentSize();
      var _loc3_ = this.getViewSize();
      var _loc2_ = new org.aswing.geom.Point(_loc3_.width - _loc4_.width,_loc3_.height - _loc4_.height);
      if(_loc2_.x < 0)
      {
         _loc2_.x = 0;
      }
      if(_loc2_.y < 0)
      {
         _loc2_.y = 0;
      }
      return _loc2_;
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(ON_STATE_CHANGED,func,obj);
   }
   function getViewportPane()
   {
      return this;
   }
   function addLayoutComponent(comp, constraints)
   {
   }
   function removeLayoutComponent(comp)
   {
   }
   function preferredLayoutSize(target)
   {
      var _loc2_ = this.getViewSize();
      var _loc5_ = this.getVisibleRowCount();
      var _loc3_;
      if(_loc5_ > 0)
      {
         _loc3_ = 20;
         if(this.getCellFactory().isAllCellHasSameHeight())
         {
            _loc3_ = this.getCellFactory().getCellHeight();
         }
         _loc2_.height = _loc5_ * _loc3_;
      }
      var _loc4_ = this.getVisibleCellWidth();
      if(_loc4_ > 0)
      {
         _loc2_.width = _loc4_;
      }
      return this.getInsets().getOutsideSize(_loc2_);
   }
   function minimumLayoutSize(target)
   {
      return this.getInsets().getOutsideSize();
   }
   function maximumLayoutSize(target)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
   function layoutContainer(target)
   {
      var _loc2_ = this.getCellFactory();
      if(_loc2_.isShareCells())
      {
         this.layoutWhenShareCells();
      }
      else if(_loc2_.isAllCellHasSameHeight())
      {
         this.layoutWhenNotShareCellsAndSameHeight();
      }
      else
      {
         this.layoutWhenNotShareCellsAndNotSameHeight();
      }
   }
   function layoutWhenShareCells()
   {
      this.checkCreateCellsWhenShareCells();
      var _loc17_ = this.getCellFactory();
      var _loc9_ = this.getModel();
      var _loc14_ = this.getInsets().getInsideBounds(this.getSize().getBounds());
      var _loc11_ = _loc14_.width;
      this.restrictionViewPos(this.viewPosition);
      var _loc18_ = Math.round(this.viewPosition.x);
      var _loc15_ = Math.round(this.viewPosition.y);
      var _loc7_ = _loc17_.getCellHeight();
      var _loc8_ = Math.floor(_loc15_ / _loc7_);
      var _loc16_ = _loc8_ * _loc7_ - _loc15_;
      var _loc13_ = _loc9_.getSize();
      var _loc12_ = _loc14_.x - _loc18_;
      var _loc6_ = _loc14_.y + _loc16_;
      var _loc10_ = _loc14_.y + _loc14_.height;
      var _loc3_ = 0;
      var _loc5_;
      var _loc2_;
      var _loc4_;
      while(_loc3_ < this.cells.getSize())
      {
         _loc5_ = org.aswing.ListCell(this.cells["get"](_loc3_));
         _loc2_ = _loc8_ + _loc3_;
         _loc4_ = _loc5_.getCellComponent();
         if(_loc2_ < _loc13_)
         {
            _loc5_.setCellValue(_loc9_.getElementAt(_loc2_));
            _loc4_.setVisible(true);
            _loc4_.setBoundsImmediately(_loc12_,_loc6_,_loc11_,_loc7_);
            if(_loc6_ < _loc10_)
            {
               this.lastVisibleIndex = _loc2_;
            }
            _loc6_ += _loc7_;
            _loc5_.setListCellStatus(this,this.isSelectedIndex(_loc2_),_loc2_);
         }
         else
         {
            _loc4_.setVisible(false);
         }
         _loc3_ = _loc3_ + 1;
      }
      this.firstVisibleIndex = _loc8_;
   }
   function layoutWhenNotShareCellsAndSameHeight()
   {
      var _loc20_ = this.getCellFactory();
      var _loc19_ = this.getModel();
      var _loc11_ = this.getInsets().getInsideBounds(this.getSize().getBounds());
      var _loc13_ = Math.max(_loc11_.width,this.viewWidth);
      this.restrictionViewPos(this.viewPosition);
      var _loc21_ = Math.round(this.viewPosition.x);
      var _loc16_ = Math.round(this.viewPosition.y);
      var _loc8_ = _loc20_.getCellHeight();
      var _loc9_ = Math.floor(_loc16_ / _loc8_);
      var _loc17_ = _loc19_.getSize();
      var _loc10_ = _loc9_ + Math.floor(_loc11_.height / _loc8_) + 2 - 1;
      if(_loc10_ >= _loc17_)
      {
         _loc10_ = _loc17_ - 1;
      }
      var _loc18_ = _loc9_ * _loc8_ - _loc16_;
      var _loc14_ = _loc11_.x - _loc21_;
      var _loc6_ = _loc11_.y + _loc18_;
      var _loc12_ = _loc11_.y + _loc11_.height;
      var _loc2_ = this.firstVisibleIndex + this.firstVisibleIndexOffset;
      while(_loc2_ < _loc9_)
      {
         org.aswing.ListCell(this.cells["get"](_loc2_)).getCellComponent().setVisible(false);
         _loc2_ = _loc2_ + 1;
      }
      var _loc15_ = this.lastVisibleIndex + this.lastVisibleIndexOffset;
      _loc2_ = _loc10_ + 1;
      while(_loc2_ <= _loc15_)
      {
         org.aswing.ListCell(this.cells["get"](_loc2_)).getCellComponent().setVisible(false);
         _loc2_ = _loc2_ + 1;
      }
      _loc2_ = _loc9_;
      var _loc3_;
      var _loc5_;
      var _loc4_;
      var _loc7_;
      while(_loc2_ <= _loc10_)
      {
         _loc3_ = org.aswing.ListCell(this.cells["get"](_loc2_));
         _loc5_ = _loc3_.getCellComponent();
         _loc5_.setVisible(true);
         _loc4_ = this.getCachedCellPreferSize(_loc3_);
         if(_loc4_ == null)
         {
            _loc4_ = _loc3_.getCellComponent().getPreferredSize();
            trace("Warnning : cell size not cached index = " + _loc2_ + ", value = " + _loc3_.getCellValue());
         }
         _loc7_ = !this.isTracksWidth() ? Math.max(_loc13_,_loc4_.width) : _loc11_.width;
         _loc5_.setBoundsImmediately(_loc14_,_loc6_,_loc7_,_loc8_);
         if(_loc6_ < _loc12_)
         {
            this.lastVisibleIndex = _loc2_;
         }
         _loc6_ += _loc8_;
         _loc3_.setListCellStatus(this,this.isSelectedIndex(_loc2_),_loc2_);
         _loc2_ = _loc2_ + 1;
      }
      this.firstVisibleIndex = _loc9_;
      this.firstVisibleIndexOffset = this.lastVisibleIndexOffset = 0;
   }
   function getCachedCellPreferSize(cell)
   {
      return org.aswing.geom.Dimension(this.cellPrefferSizes["get"](cell.getCellComponent().getID()));
   }
   function layoutWhenNotShareCellsAndNotSameHeight()
   {
      var _loc22_ = this.getCellFactory();
      var _loc20_ = this.getModel();
      var _loc14_ = this.getInsets().getInsideBounds(this.getSize().getBounds());
      var _loc17_ = Math.max(_loc14_.width,this.viewWidth);
      this.restrictionViewPos(this.viewPosition);
      var _loc21_ = Math.round(this.viewPosition.x);
      var _loc13_ = Math.round(this.viewPosition.y);
      var _loc7_ = 0;
      var _loc12_ = this.cells.getSize();
      var _loc8_ = 0;
      var _loc15_ = 0;
      var _loc4_ = 0;
      var _loc3_;
      var _loc2_;
      while(_loc4_ < _loc12_)
      {
         _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
         _loc2_ = this.getCachedCellPreferSize(_loc3_);
         if(_loc2_ == null)
         {
            _loc2_ = _loc3_.getCellComponent().getPreferredSize();
            trace("Warnning : cell size not cached index = " + _loc4_ + ", value = " + _loc3_.getCellValue());
         }
         _loc8_ += _loc2_.height;
         if(_loc8_ >= _loc13_)
         {
            _loc7_ = _loc4_;
            _loc15_ = - (_loc2_.height - (_loc8_ - _loc13_));
            break;
         }
         _loc4_ = _loc4_ + 1;
      }
      var _loc23_ = _loc20_.getSize();
      var _loc18_ = _loc14_.x - _loc21_;
      var _loc5_ = _loc14_.y + _loc15_;
      var _loc10_ = _loc14_.y + _loc14_.height;
      var _loc16_ = -1;
      var _loc11_ = _loc7_;
      _loc4_ = _loc7_;
      var _loc6_;
      var _loc9_;
      while(_loc4_ < _loc12_)
      {
         _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
         _loc6_ = _loc3_.getCellComponent();
         _loc2_ = this.getCachedCellPreferSize(_loc3_);
         if(_loc2_ == null)
         {
            _loc2_ = _loc3_.getCellComponent().getPreferredSize();
            trace("Warnning : cell size not cached index = " + _loc4_ + ", value = " + _loc3_.getCellValue());
         }
         _loc3_.setListCellStatus(this,this.isSelectedIndex(_loc4_),_loc4_);
         _loc6_.setVisible(true);
         _loc9_ = !this.isTracksWidth() ? Math.max(_loc17_,_loc2_.width) : _loc14_.width;
         _loc6_.setBoundsImmediately(_loc18_,_loc5_,_loc9_,_loc2_.height);
         if(_loc5_ < _loc10_)
         {
            _loc16_ = _loc4_;
         }
         _loc5_ += _loc2_.height;
         _loc11_ = _loc4_;
         if(_loc5_ >= _loc10_)
         {
            break;
         }
         _loc4_ = _loc4_ + 1;
      }
      _loc4_ = this.firstVisibleIndex + this.firstVisibleIndexOffset;
      while(_loc4_ < _loc7_)
      {
         org.aswing.ListCell(this.cells["get"](_loc4_)).getCellComponent().setVisible(false);
         _loc4_ = _loc4_ + 1;
      }
      var _loc19_ = this.lastVisibleIndex + this.lastVisibleIndexOffset;
      _loc4_ = _loc11_ + 1;
      while(_loc4_ <= _loc19_)
      {
         org.aswing.ListCell(this.cells["get"](_loc4_)).getCellComponent().setVisible(false);
         _loc4_ = _loc4_ + 1;
      }
      this.lastVisibleIndex = _loc16_;
      this.firstVisibleIndex = _loc7_;
      this.firstVisibleIndexOffset = this.lastVisibleIndexOffset = 0;
   }
   function getLayoutAlignmentX(target)
   {
      return 0;
   }
   function getLayoutAlignmentY(target)
   {
      return 0;
   }
   function invalidateLayout(target)
   {
   }
   function intervalAdded(e)
   {
      var _loc11_ = this.getCellFactory();
      var _loc9_ = this.getModel();
      var _loc5_ = this.viewWidth;
      var _loc8_ = this.viewHeight;
      var _loc10_ = _loc11_.isAllCellHasSameHeight();
      var _loc6_ = e.getIndex0();
      var _loc7_ = e.getIndex1();
      _loc6_ = Math.min(_loc6_,_loc7_);
      _loc7_ = Math.max(_loc6_,_loc7_);
      var _loc4_;
      var _loc2_;
      var _loc3_;
      if(_loc11_.isShareCells())
      {
         _loc5_ = this.getPreferredCellWidthWhenNoCount();
         _loc8_ = _loc9_.getSize() * _loc11_.getCellHeight();
      }
      else
      {
         _loc4_ = _loc6_;
         while(_loc4_ <= _loc7_)
         {
            _loc2_ = this.createNewCell();
            this.cells.append(_loc2_,_loc4_);
            _loc2_.setCellValue(_loc9_.getElementAt(_loc4_));
            this.addCellToContainer(_loc2_);
            _loc3_ = _loc2_.getCellComponent().getPreferredSize();
            _loc2_.getCellComponent().setVisible(false);
            this.cellPrefferSizes.put(_loc2_.getCellComponent().getID(),_loc3_);
            if(_loc3_.width > _loc5_)
            {
               _loc5_ = _loc3_.width;
               this.maxWidthCell = _loc2_;
            }
            _loc5_ = Math.max(_loc5_,_loc3_.width);
            if(!_loc10_)
            {
               _loc8_ += _loc3_.height;
            }
            _loc4_ = _loc4_ + 1;
         }
         if(_loc10_)
         {
            _loc8_ = _loc9_.getSize() * _loc11_.getCellHeight();
         }
         if(_loc6_ <= this.lastVisibleIndex + this.lastVisibleIndexOffset)
         {
            if(_loc6_ >= this.firstVisibleIndex + this.firstVisibleIndexOffset)
            {
               this.lastVisibleIndexOffset += _loc7_ - _loc6_ + 1;
            }
            else if(_loc6_ < this.firstVisibleIndex + this.firstVisibleIndexOffset)
            {
               this.firstVisibleIndexOffset += this.lastVisibleIndexOffset = _loc7_ - _loc6_ + 1;
            }
         }
      }
      this.viewWidth = _loc5_;
      this.viewHeight = _loc8_;
      this.getSelectionModel().insertIndexInterval(_loc6_,_loc7_ - _loc6_ + 1,true);
      this.revalidate();
   }
   function intervalRemoved(e)
   {
      var _loc11_ = this.getCellFactory();
      var _loc12_ = this.getModel();
      var _loc6_ = this.viewWidth;
      var _loc8_ = this.viewHeight;
      var _loc9_ = _loc11_.isAllCellHasSameHeight();
      var _loc5_ = e.getIndex0();
      var _loc7_ = e.getIndex1();
      _loc5_ = Math.min(_loc5_,_loc7_);
      _loc7_ = Math.max(_loc5_,_loc7_);
      var _loc10_;
      var _loc4_;
      var _loc3_;
      var _loc2_;
      if(_loc11_.isShareCells())
      {
         _loc6_ = this.getPreferredCellWidthWhenNoCount();
         _loc8_ = _loc12_.getSize() * _loc11_.getCellHeight();
      }
      else
      {
         _loc10_ = false;
         _loc4_ = _loc5_;
         while(_loc4_ <= _loc7_)
         {
            _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
            if(_loc3_ == this.maxWidthCell)
            {
               _loc10_ = true;
            }
            if(!_loc9_)
            {
               _loc2_ = this.getCachedCellPreferSize(_loc3_);
               if(_loc2_ == null)
               {
                  _loc2_ = _loc3_.getCellComponent().getPreferredSize();
                  trace("Warnning : cell size not cached index = " + _loc4_ + ", value = " + _loc3_.getCellValue());
               }
               _loc8_ -= _loc2_.height;
            }
            this.removeCellFromeContainer(_loc3_);
            this.cellPrefferSizes.remove(_loc3_.getCellComponent().getID());
            _loc4_ = _loc4_ + 1;
         }
         this.cells.removeRange(_loc5_,_loc7_);
         if(_loc9_)
         {
            _loc8_ = _loc12_.getSize() * _loc11_.getCellHeight();
         }
         if(_loc10_)
         {
            _loc6_ = 0;
            _loc4_ = this.cells.getSize() - 1;
            while(_loc4_ >= 0)
            {
               _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
               _loc2_ = this.getCachedCellPreferSize(_loc3_);
               if(_loc2_ == null)
               {
                  _loc2_ = _loc3_.getCellComponent().getPreferredSize();
                  trace("Warnning : cell size not cached index = " + _loc4_ + ", value = " + _loc3_.getCellValue());
               }
               if(_loc2_.width > _loc6_)
               {
                  _loc6_ = _loc2_.width;
                  this.maxWidthCell = _loc3_;
               }
               _loc4_ = _loc4_ - 1;
            }
         }
         if(_loc5_ <= this.lastVisibleIndex + this.lastVisibleIndexOffset)
         {
            if(_loc5_ >= this.firstVisibleIndex + this.firstVisibleIndexOffset)
            {
               this.lastVisibleIndexOffset -= _loc7_ - _loc5_ + 1;
            }
            else if(_loc5_ < this.firstVisibleIndex + this.firstVisibleIndexOffset)
            {
               this.firstVisibleIndexOffset -= this.lastVisibleIndexOffset = _loc7_ - _loc5_ + 1;
            }
         }
      }
      this.viewWidth = _loc6_;
      this.viewHeight = _loc8_;
      this.getSelectionModel().removeIndexInterval(_loc5_,_loc7_);
      this.revalidate();
   }
   function contentsChanged(e)
   {
      var _loc13_ = this.getCellFactory();
      var _loc12_ = this.getModel();
      var _loc6_ = this.viewWidth;
      var _loc7_ = this.viewHeight;
      var _loc14_ = _loc13_.isAllCellHasSameHeight();
      var _loc11_ = e.getIndex0();
      var _loc10_ = e.getIndex1();
      _loc11_ = Math.min(_loc11_,_loc10_);
      _loc10_ = Math.max(_loc11_,_loc10_);
      var _loc9_;
      var _loc4_;
      var _loc8_;
      var _loc3_;
      var _loc2_;
      var _loc5_;
      if(_loc13_.isShareCells())
      {
         _loc6_ = this.getPreferredCellWidthWhenNoCount();
         _loc7_ = _loc12_.getSize() * _loc13_.getCellHeight();
      }
      else
      {
         _loc9_ = false;
         _loc4_ = _loc11_;
         while(_loc4_ <= _loc10_)
         {
            _loc8_ = _loc12_.getElementAt(_loc4_);
            _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
            _loc2_ = this.getCachedCellPreferSize(_loc3_);
            if(_loc2_ == null)
            {
               _loc2_ = _loc3_.getCellComponent().getPreferredSize();
               trace("Warnning : cell size not cached index = " + _loc4_ + ", value = " + _loc3_.getCellValue());
            }
            if(_loc3_ == this.maxWidthCell)
            {
               _loc7_ -= _loc2_.height;
               _loc3_.setCellValue(_loc8_);
               _loc5_ = _loc3_.getCellComponent().getPreferredSize();
               this.cellPrefferSizes.put(_loc3_.getCellComponent().getID(),_loc5_);
               if(_loc5_.width < _loc2_.width)
               {
                  _loc9_ = true;
               }
               else
               {
                  _loc6_ = _loc5_.width;
               }
               _loc7_ += _loc5_.height;
            }
            else
            {
               _loc7_ -= _loc2_.height;
               _loc3_.setCellValue(_loc8_);
               _loc5_ = _loc3_.getCellComponent().getPreferredSize();
               this.cellPrefferSizes.put(_loc3_.getCellComponent().getID(),_loc5_);
               _loc7_ += _loc5_.height;
               if(!_loc9_)
               {
                  if(_loc5_.width > _loc6_)
                  {
                     this.maxWidthCell = _loc3_;
                     _loc6_ = _loc5_.width;
                  }
               }
            }
            _loc4_ = _loc4_ + 1;
         }
         if(_loc14_)
         {
            _loc7_ = _loc12_.getSize() * _loc13_.getCellHeight();
         }
         if(_loc9_ || this.maxWidthCell == null)
         {
            _loc6_ = 0;
            _loc4_ = this.cells.getSize() - 1;
            while(_loc4_ >= 0)
            {
               _loc3_ = org.aswing.ListCell(this.cells["get"](_loc4_));
               _loc2_ = this.getCachedCellPreferSize(_loc3_);
               if(_loc2_ == null)
               {
                  _loc2_ = _loc3_.getCellComponent().getPreferredSize();
                  trace("Warnning : cell size not cached index = " + _loc4_ + ", value = " + _loc3_.getCellValue());
               }
               if(_loc2_.width > _loc6_)
               {
                  _loc6_ = _loc2_.width;
                  this.maxWidthCell = _loc3_;
               }
               _loc4_ = _loc4_ - 1;
            }
         }
      }
      this.viewWidth = _loc6_;
      this.viewHeight = _loc7_;
      this.revalidate();
   }
   function __selectionListener(source, firstIndex, lastIndex)
   {
      this.dispatchEvent(this.createEventObj(ON_SELECTION_CHANGED,firstIndex,lastIndex));
      this.revalidate();
   }
   function initItemHandler()
   {
      this.itemHandler = new Object();
      this.itemHandler[org.aswing.Component.ON_PRESS] = org.aswing.util.Delegate.create(this,this.____onItemPress);
      this.itemHandler[org.aswing.Component.ON_RELEASE] = org.aswing.util.Delegate.create(this,this.____onItemRelease);
      this.itemHandler[org.aswing.Component.ON_RELEASEOUTSIDE] = org.aswing.util.Delegate.create(this,this.____onItemReleaseOutside);
      this.itemHandler[org.aswing.Component.ON_ROLLOVER] = org.aswing.util.Delegate.create(this,this.____onItemRollOver);
      this.itemHandler[org.aswing.Component.ON_ROLLOUT] = org.aswing.util.Delegate.create(this,this.____onItemRollOut);
      this.itemHandler[org.aswing.Component.ON_CLICKED] = org.aswing.util.Delegate.create(this,this.____onItemClicked);
   }
   function createItemEventObj(source, type)
   {
      var _loc2_ = this.getCellByCellComponent(source);
      var _loc3_ = this.createEventObj(type,_loc2_.getCellValue(),_loc2_);
      return _loc3_;
   }
   function getItemIndexByCellComponent(item)
   {
      var _loc2_ = this.comToCellMap["get"](item.getID());
      return this.getItemIndexByCell(_loc2_);
   }
   function getItemIndexByCell(cell)
   {
      if(this.getCellFactory().isShareCells())
      {
         return this.firstVisibleIndex + this.cells.indexOf(cell);
      }
      return this.cells.indexOf(cell);
   }
   function getCellByCellComponent(item)
   {
      return org.aswing.ListCell(this.comToCellMap["get"](item.getID()));
   }
   function getCellByIndex(index)
   {
      if(this.getCellFactory().isShareCells())
      {
         return org.aswing.ListCell(this.cells["get"](index - this.firstVisibleIndex));
      }
      return org.aswing.ListCell(this.cells["get"](index));
   }
   function __onItemPress(source)
   {
      this.dispatchEvent(this.createItemEventObj(source,ON_ITEM_PRESS));
      this.parent.__onChildPressed(this);
      this.requestFocus();
   }
   function __onItemRelease(source)
   {
      this.dispatchEvent(this.createItemEventObj(source,ON_ITEM_RELEASE));
   }
   function __onItemReleaseOutside(source)
   {
      this.dispatchEvent(this.createItemEventObj(source,ON_ITEM_RELEASEOUTSIDE));
   }
   function __onItemRollOver(source)
   {
      this.dispatchEvent(this.createItemEventObj(source,ON_ITEM_ROLLOVER));
   }
   function __onItemRollOut(source)
   {
      this.dispatchEvent(this.createItemEventObj(source,ON_ITEM_ROLLOUT));
   }
   function __onItemClicked(source, clickCount)
   {
      var _loc2_ = this.getCellByCellComponent(source);
      var _loc3_ = this.createEventObj(ON_ITEM_CLICKED,_loc2_.getCellValue(),_loc2_,clickCount);
      this.dispatchEvent(_loc3_);
   }
   function ____onItemPress(source)
   {
      this.__onItemPress(source);
   }
   function ____onItemRelease(source)
   {
      this.__onItemRelease(source);
   }
   function ____onItemReleaseOutside(source)
   {
      this.__onItemReleaseOutside(source);
   }
   function ____onItemRollOver(source)
   {
      this.__onItemRollOver(source);
   }
   function ____onItemRollOut(source)
   {
      this.__onItemRollOut(source);
   }
   function ____onItemClicked(source, clickCount)
   {
      this.__onItemClicked(source,clickCount);
   }
   function __onDragRecognized(dragInitiator, touchedChild)
   {
      var _loc8_;
      var _loc9_;
      var _loc7_;
      var _loc6_;
      var _loc4_;
      var _loc2_;
      var _loc5_;
      var _loc3_;
      if(this.isAutoDnDInitiatorAllown())
      {
         _loc8_ = this.getSelectedIndices();
         _loc9_ = new org.aswing.dnd.ListSourceData("ListSourceData",_loc8_);
         _loc7_ = this.getFirstVisibleIndex();
         _loc6_ = this.getLastVisibleIndex();
         _loc4_ = this.getMousePosition();
         _loc2_ = new org.aswing.geom.Rectangle();
         _loc5_ = _loc4_.y;
         _loc3_ = _loc7_;
         while(_loc3_ <= _loc6_)
         {
            _loc2_ = this.getCellByIndex(_loc3_).getCellComponent().getBounds(_loc2_);
            if(_loc4_.y < _loc2_.y + _loc2_.height)
            {
               _loc5_ = _loc2_.y;
               break;
            }
            _loc3_ = _loc3_ + 1;
         }
         org.aswing.dnd.DragManager.startDrag(this,_loc9_,new org.aswing.dnd.ListDragImage(this,_loc5_));
      }
   }
   function __onDragEnter(source, dragInitiator, sourceData, mousePos)
   {
      this.dndInsertPosition = -1;
      if(!(this.isAcceptableListSourceData(dragInitiator,sourceData) && this.isAutoDnDDropTargetAllown()))
      {
         org.aswing.dnd.DragManager.getCurrentDragImage().switchToRejectImage();
      }
      else
      {
         org.aswing.dnd.DragManager.getCurrentDragImage().switchToAcceptImage();
         this.checkStartDnDAutoScroll();
      }
   }
   function __onDragOverring(source, dragInitiator, sourceData, mousePos)
   {
      if(this.isAcceptableListSourceData(dragInitiator,sourceData) && this.isAutoDnDDropTargetAllown())
      {
         this.checkStartDnDAutoScroll();
         this.drawInsertLine();
      }
   }
   function __onDragExit(source, dragInitiator, sourceData, mousePos)
   {
      this.checkStopDnDAutoScroll();
   }
   function __onDragDrop(source, dragInitiator, sourceData, mousePos)
   {
      this.checkStopDnDAutoScroll();
      var _loc2_;
      var _loc7_;
      var _loc5_;
      var _loc3_;
      var _loc9_;
      var _loc8_;
      var _loc10_;
      var _loc4_;
      var _loc6_;
      var _loc11_;
      if(this.isAcceptableListSourceData(dragInitiator,sourceData) && this.isAutoDnDDropTargetAllown())
      {
         if(this.dndInsertPosition >= 0)
         {
            _loc2_ = org.aswing.dnd.ListSourceData(sourceData).getItemIndices();
            if(_loc2_ == null || _loc2_.length == null || _loc2_.length <= 0)
            {
               return undefined;
            }
            _loc7_ = org.aswing.overflow.JList(dragInitiator);
            _loc5_ = new Array(_loc2_.length);
            _loc3_ = 0;
            while(_loc3_ < _loc2_.length)
            {
               _loc5_[_loc3_] = _loc7_.getModel().getElementAt(_loc2_[_loc3_]);
               _loc3_ = _loc3_ + 1;
            }
            _loc9_ = 0;
            if(_loc7_.getAutoDragAndDropType() == DND_MOVE)
            {
               _loc8_ = org.aswing.MutableListModel(_loc7_.getModel());
               _loc10_ = _loc8_ == this.getModel();
               _loc3_ = 0;
               while(_loc3_ < _loc2_.length)
               {
                  _loc4_ = _loc2_[_loc3_];
                  _loc8_.removeElementAt(_loc4_ - _loc3_);
                  if(_loc10_ && _loc4_ < this.dndInsertPosition)
                  {
                     _loc9_ = _loc9_ + 1;
                  }
                  _loc3_ = _loc3_ + 1;
               }
            }
            _loc6_ = this.dndInsertPosition - _loc9_;
            _loc11_ = org.aswing.MutableListModel(this.getModel());
            _loc3_ = 0;
            while(_loc3_ < _loc5_.length)
            {
               _loc11_.insertElementAt(_loc5_[_loc3_],_loc6_);
               _loc6_ = _loc6_ + 1;
               _loc3_ = _loc3_ + 1;
            }
            return undefined;
         }
      }
      org.aswing.dnd.DragManager.setDropMotion(org.aswing.dnd.DragManager.DEFAULT_REJECT_DROP_MOTION);
   }
   function isAcceptableListSourceData(dragInitiator, sd)
   {
      return sd instanceof org.aswing.dnd.ListSourceData && this.isDragAcceptableInitiator(dragInitiator);
   }
   function isMutableModel()
   {
      return this.getModel() instanceof org.aswing.MutableListModel;
   }
   function checkStartDnDAutoScroll()
   {
      if(this.dndAutoScrollTimer == null)
      {
         this.dndAutoScrollTimer = new org.aswing.util.Timer(200);
         this.dndAutoScrollTimer.addActionListener(this.__dndAutoScroll,this);
      }
      if(!this.dndAutoScrollTimer.isRunning())
      {
         this.dndAutoScrollTimer.start();
      }
      if(!org.aswing.util.MCUtils.isMovieClipExist(this.dnd_line_mc))
      {
         this.dnd_line_mc = this.createMovieClip("line_mc");
      }
   }
   function checkStopDnDAutoScroll()
   {
      if(this.dndAutoScrollTimer != null)
      {
         this.dndAutoScrollTimer.stop();
      }
      if(this.dnd_line_mc != null)
      {
         this.dnd_line_mc.removeMovieClip();
         this.dnd_line_mc = null;
      }
   }
   function __dndAutoScroll()
   {
      var _loc3_ = this.getCellByIndex(this.getLastVisibleIndex()).getCellComponent().getBounds();
      var _loc5_ = this.getCellByIndex(this.getFirstVisibleIndex()).getCellComponent().getBounds();
      var _loc2_ = this.getViewPosition();
      var _loc4_ = this.getMousePosition();
      var _loc6_ = this.getInsets();
      if(_loc4_.y < _loc6_.top + _loc5_.height / 2)
      {
         _loc2_.y -= _loc5_.height;
         this.setViewPosition(_loc2_);
         this.drawInsertLine();
      }
      else if(_loc4_.y > this.getHeight() - _loc6_.bottom - _loc3_.height / 2)
      {
         _loc2_.y += _loc3_.height;
         this.setViewPosition(_loc2_);
         this.drawInsertLine();
      }
   }
   function drawInsertLine()
   {
      var _loc8_ = this.getFirstVisibleIndex();
      var _loc6_ = this.getLastVisibleIndex();
      var _loc7_ = this.getMousePosition();
      var _loc2_ = new org.aswing.geom.Rectangle();
      var _loc4_ = -1;
      var _loc5_;
      var _loc3_ = _loc8_;
      while(_loc3_ <= _loc6_)
      {
         _loc2_ = this.getCellByIndex(_loc3_).getCellComponent().getBounds(_loc2_);
         if(_loc7_.y < _loc2_.y + _loc2_.height / 2)
         {
            _loc4_ = _loc3_;
            _loc5_ = _loc2_.y;
            break;
         }
         _loc3_ = _loc3_ + 1;
      }
      if(_loc4_ < 0)
      {
         _loc2_ = this.getCellByIndex(_loc6_).getCellComponent().getBounds(_loc2_);
         _loc4_ = _loc6_ + 1;
         _loc5_ = _loc2_.y + _loc2_.height;
      }
      this.dndInsertPosition = _loc4_;
      this.dnd_line_mc.clear();
      var _loc11_ = new org.aswing.graphics.Graphics(this.dnd_line_mc);
      var _loc10_ = new org.aswing.graphics.Pen(0,2,70);
      var _loc9_ = this.getInsets();
      _loc11_.drawLine(_loc10_,_loc9_.left + 1,_loc5_,this.getWidth() - _loc9_.right - 1,_loc5_);
   }
   function ____onDragRecognized(dragInitiator, touchedChild)
   {
      this.__onDragRecognized(dragInitiator,touchedChild);
   }
   function ____onDragEnter(source, dragInitiator, sourceData, mousePos)
   {
      this.__onDragEnter(source,dragInitiator,sourceData,mousePos);
   }
   function ____onDragOverring(source, dragInitiator, sourceData, mousePos)
   {
      this.__onDragOverring(source,dragInitiator,sourceData,mousePos);
   }
   function ____onDragExit(source, dragInitiator, sourceData, mousePos)
   {
      this.__onDragExit(source,dragInitiator,sourceData,mousePos);
   }
   function ____onDragDrop(source, dragInitiator, sourceData, mousePos)
   {
      this.__onDragDrop(source,dragInitiator,sourceData,mousePos);
   }
}
