class NetComms
{
   var ID;
   var clientID;
   var cmds;
   var connected;
   var llv;
   var loadOK;
   var myRoomNum;
   var oppID;
   var oppRID;
   var received;
   var ref;
   var sendOK;
   var slv;
   var smartFox;
   var sndCmds;
   function NetComms()
   {
      this.received = new Object();
      this.sndCmds = [];
      this.cmds = [];
      this.sendOK = true;
      this.loadOK = true;
      this.ID = 0;
      this.connected = false;
      this.myRoomNum = Math.floor(Math.random() * 100000);
   }
   function Connect()
   {
      this.smartFox = new it.gotoandplay.smartfoxserver.SmartFoxClient();
      this.smartFox.onConnection = this.handleConnection;
      this.smartFox.onLogin = this.handleOnLogin;
      this.smartFox.onJoinRoom = this.handleJoinRoom;
      this.smartFox.onRoundTripResponse = this.handleRoundTripResponse;
      this.smartFox.onUserEnterRoom = this.handleUserEnterRoom;
      this.smartFox.onUserVariablesUpdate = this.handleUserVariablesUpdate;
      this.smartFox.connect("65.110.55.10",9339);
   }
   function Login()
   {
      this.smartFox.login("DesktopTD","Player" + this.clientID,"");
   }
   function JoinRoom()
   {
      this.smartFox.autoJoin();
   }
   function Ping()
   {
      this.smartFox.roundTripBench();
   }
   function RequestGame()
   {
      var _loc2_ = {roomNum:this.myRoomNum,request:true};
      this.smartFox.setUserVariables(_loc2_);
   }
   function CreateMyRoom()
   {
      var _loc2_ = new Object();
      _loc2_.name = "GR" + this.myRoomNum;
      _loc2_.maxUsers = 2;
      this.smartFox.createRoom(_loc2_);
   }
   function StartGame(UserName)
   {
      if(this.oppID != undefined)
      {
         this.smartFox.sendPrivateMessage("START",this.oppID);
         this.smartFox.joinRoom("GR" + this.oppRID);
      }
      else
      {
         trace("no other user");
      }
   }
   function GetUserID()
   {
      var _loc9_ = int(this.smartFox.getActiveRoom());
      trace(_loc9_);
      var _loc8_ = this.smartFox.getRoom(_loc9_);
      trace(_loc8_.getName());
      var _loc5_ = _loc8_.getUserList();
      var _loc2_;
      var _loc3_;
      var _loc4_;
      var _loc6_;
      for(var _loc7_ in _loc5_)
      {
         _loc2_ = _loc5_[_loc7_];
         _loc3_ = _loc2_.getName();
         _loc4_ = _loc2_.getId();
         trace(_loc3_ + ":" + _loc4_);
         if(_loc3_ != this.smartFox.myUserName)
         {
            _loc6_ = _loc2_.variables;
            return _loc4_;
         }
      }
   }
   function CreateNewRoom()
   {
   }
   function handleConnection(success)
   {
      if(success)
      {
         trace("Connection succesfull!");
         this.connected = true;
      }
      else
      {
         trace("Can\'t connect!");
         this.connected = false;
      }
   }
   function handleOnLogin(resObj)
   {
      if(resObj.success)
      {
         trace("Login");
      }
      else
      {
         trace("Login fail");
      }
   }
   function handleJoinRoom(roomObj)
   {
      trace("Joined room:" + roomObj.getName());
      if(roomObj.getName() == "Waiting")
      {
         _root.game.netComms.CreateMyRoom();
      }
   }
   function handleUserEnterRoom(fromRoom, user)
   {
      trace("UserEnter:" + user.getName());
   }
   function handleUserLeaveRoom(fromRoom, userID, userName)
   {
      trace("UserLeave:" + userName);
   }
   function handleUserVariablesUpdate(user)
   {
      var _loc3_ = user.getVariables();
      trace(user.getName() + " UserVariables");
      var _loc5_ = _loc3_.request;
      var _loc4_ = _loc3_.roomNum;
      if(_loc5_)
      {
         trace("requested OK " + user.getId());
         _root.game.mpPanel.btnACK._visible = true;
         _root.game.mpPanel.btnACK.msg.text = user.getName();
         _root.game.netComms.oppID = user.getId();
         _root.game.netComms.oppRID = _loc4_;
      }
   }
   function handleRoundTripResponse(trip)
   {
      trace("Ping:" + trip);
   }
   function AutoJoin()
   {
      this.smartFox.autoJoin();
   }
   function Reset()
   {
      this.sndCmds = [];
      this.cmds = [];
      this.sendOK = true;
      this.loadOK = true;
      this.ID = 0;
   }
   function FrameTick(frame)
   {
      var _loc4_ = 0;
      var _loc3_;
      var _loc6_;
      var _loc5_;
      while(_loc4_ < this.cmds.length)
      {
         _loc3_ = this.cmds[_loc4_];
         if(_loc3_.expFrame == frame)
         {
            if(_loc3_.ack)
            {
               _loc6_ = int(_loc3_.cmd.substr(0,1));
               _loc5_ = _loc3_.cmd.substr(1,2);
               if(_loc5_ == "AT")
               {
                  _root.game.PlaceTowerFromComms(_loc3_.cmd.substr(3));
               }
            }
         }
         _loc4_ = _loc4_ + 1;
      }
   }
   function AddCommand(frame, expFrame, cmd)
   {
      var _loc2_ = {id:++this.ID,frame:frame,expFrame:expFrame,cmd:cmd,ack:false,sentFrame:0};
      this.cmds.push(_loc2_);
      trace("AC:" + _loc2_);
   }
   function ServerLoad(frame)
   {
      if(this.loadOK)
      {
         this.llv = new LoadVars();
         this.llv.ref = this;
         this.loadOK = false;
         this.llv.onLoad = function(success)
         {
            if(success)
            {
               trace("load ok");
               this.ref.DecodeLoad();
               this.ref.loadOK = true;
            }
            else
            {
               trace("load fail");
               this.ref.loadOK = true;
            }
         };
         this.llv.load("http://www.handdrawngames.com/desktoptd/ServerLoad.asp?cid=" + this.clientID + "&frame=" + frame);
      }
   }
   function ServerSend(frame)
   {
      var _loc3_;
      trace("Send");
      var _loc2_;
      if(this.sendOK)
      {
         this.sndCmds = [];
         _loc2_ = 0;
         while(_loc2_ < this.cmds.length)
         {
            _loc3_ = this.cmds[_loc2_];
            if(!_loc3_.ack && _loc3_.sentFrame == 0)
            {
               this.sndCmds.push(_loc3_);
            }
            _loc2_ = _loc2_ + 1;
         }
         if(this.sndCmds.length > 0)
         {
            this.SendCommands();
         }
      }
   }
   function SendCommands(frame)
   {
      this.slv = new LoadVars();
      this.slv.ref = this;
      this.slv.frame = frame;
      this.sendOK = false;
      this.slv.onLoad = function(success)
      {
         if(success)
         {
            trace("send ok");
            this.ref.DecodeSave();
            this.ref.sendOK = true;
         }
         else
         {
            trace("send fail");
            this.ref.sendOK = true;
         }
      };
      var _loc2_ = this.CreateURLArguments();
      trace("Send Args:" + _loc2_);
      this.slv.load("http://www.handdrawngames.com/desktoptd/ServerSave.asp?" + _loc2_);
      this.sendOK = false;
   }
   function DecodeSave()
   {
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.sndCmds.length)
      {
         _loc3_ = this.sndCmds[_loc2_];
         _loc3_.sentFrame = this.slv.frame;
         _loc2_ = _loc2_ + 1;
      }
   }
   function DecodeLoad()
   {
      var _loc4_ = int(this.llv.id);
      var _loc5_ = int(this.llv.cid);
      var _loc2_;
      var _loc3_;
      if(_loc5_ == this.clientID)
      {
         _loc2_ = 0;
         while(_loc2_ < this.cmds.length)
         {
            _loc3_ = this.cmds[_loc2_];
            if(_loc3_.id == _loc4_)
            {
               trace("ID ACK:" + _loc4_);
               _loc3_.ack = true;
               break;
            }
            _loc2_ = _loc2_ + 1;
         }
      }
   }
   function CreateURLArguments()
   {
      var _loc4_ = "";
      var _loc3_ = 0;
      var _loc2_;
      while(_loc3_ < this.sndCmds.length)
      {
         _loc2_ = this.sndCmds[_loc3_];
         _loc4_ = _loc4_.concat("cid=" + this.clientID + "&id=" + _loc2_.id,"&frame=" + _loc2_.frame,"&expFrame=" + _loc2_.expFrame,"&cmd=" + _loc2_.cmd);
         _loc3_ = _loc3_ + 1;
      }
      return _loc4_;
   }
}
